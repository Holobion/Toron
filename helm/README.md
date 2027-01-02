# Toron Helm chart

Deploys Toron on Kubernetes: PostgreSQL, the backend, the PowerSync service and
the frontend. It is the counterpart of `docker-compose.yml`.

## The `files` folder

PostgreSQL and PowerSync need configuration files when they start. Docker Compose
mounts them from the repository; on Kubernetes, the chart copies their content
into ConfigMaps. Helm only reads files inside the chart, so `files` holds
symbolic links to the originals rather than copies:

| Link | Original | Used by |
| --- | --- | --- |
| `files/db` | [`db/`](../db) | `templates/postgresql/configmap.yaml` |
| `files/powersync` | [`powersync/`](../powersync) | `templates/powersync/configmap.yaml` |

- Edit the originals. Docker Compose and Kubernetes then share the same files.
- A change in `powersync/` restarts the PowerSync pod on the next deployment.
- A change in `db/` has no effect on an existing database (see [Limits](#limits)).
- Render the chart from a clone of the repository, as Argo CD does: the links
  lead nowhere if the `helm` folder is copied alone.

## Before installing

- **One release per namespace.** Nginx in the frontend image forwards to Services
  named `backend` and `powersync`.
- **HTTPS in front of the Ingress.** Over plain HTTP, browsers refuse the session
  cookie and the local database never syncs. Only `localhost` is exempt.
- **Two Secrets**, which the chart never creates:

| Secret | Key | Value |
| --- | --- | --- |
| `toron-postgresql` | `postgres-password` | Password of the database owner, letters and digits only |
| `toron-postgresql` | `powersync-password` | Password of the replication role, letters and digits only |
| `toron-signing-key` | `jwt-private-key` | Ed25519 private key, PKCS#8 PEM (see [BACKEND.md](../doc/BACKEND.md#signing-key)) |

```bash
kubectl create namespace toron
```

```bash
kubectl create secret generic toron-postgresql -n toron --from-literal=postgres-password="$(openssl rand -hex 32)" --from-literal=powersync-password="$(openssl rand -hex 32)"
```

```bash
openssl genpkey -algorithm ed25519 | kubectl create secret generic toron-signing-key -n toron --from-file=jwt-private-key=/dev/stdin
```

## Installing

```bash
helm upgrade --install toron ./helm -n toron --set ingress.enabled=true --set 'ingress.hosts={toron.example.com}'
```

Every setting is described in [`values.yaml`](values.yaml). The images default to
the `appVersion` of the chart.

The backend and PowerSync exit while PostgreSQL is not ready, so they restart a
few times on the first start.

To try it without an Ingress, open <http://localhost:8000> after:

```bash
kubectl port-forward -n toron svc/toron 8000:80
```

## Versions

`appVersion` follows the releases automatically. Raise the chart `version` by
hand when you change the templates or the default values (see
[CONTRIBUTING.md](../CONTRIBUTING.md#helm-chart-changes)).

## Limits

- PostgreSQL runs its scripts and reads its passwords only when its volume is
  empty. Changing a password in the Secret does not change it in the database.
- Moving to a new major version of PostgreSQL needs a data migration.
- The backend sees the address of the ingress controller, not the client's:
  `backend.authRateLimitPerMinute` is shared by every user.
- The Linux application syncs over WebSocket: the ingress controller, and any
  proxy before it, must forward WebSocket upgrades on `/powersync/` (see
  [DEVOPS.md](../doc/DEVOPS.md#powersync)).
