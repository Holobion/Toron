{{- define "toron.name" -}}
{{- default .Chart.Name .Values.nameOverride | trunc 63 | trimSuffix "-" }}
{{- end }}

{{- define "toron.fullname" -}}
{{- if .Values.fullnameOverride }}
{{- .Values.fullnameOverride | trunc 50 | trimSuffix "-" }}
{{- else }}
{{- $name := include "toron.name" . }}
{{- if contains $name .Release.Name }}
{{- .Release.Name | trunc 50 | trimSuffix "-" }}
{{- else }}
{{- printf "%s-%s" .Release.Name $name | trunc 50 | trimSuffix "-" }}
{{- end }}
{{- end }}
{{- end }}

{{- /* Labels of one component. Takes a dict: root (the chart context), component (its name). */ -}}
{{- define "toron.labels" -}}
helm.sh/chart: {{ printf "%s-%s" .root.Chart.Name .root.Chart.Version | replace "+" "_" | trunc 63 | trimSuffix "-" }}
{{ include "toron.selectorLabels" . }}
app.kubernetes.io/version: {{ .root.Chart.AppVersion | quote }}
app.kubernetes.io/managed-by: {{ .root.Release.Service }}
{{- end }}

{{- /* Labels selecting the pods of one component. Takes the same dict as toron.labels. */ -}}
{{- define "toron.selectorLabels" -}}
app.kubernetes.io/name: {{ include "toron.name" .root }}
app.kubernetes.io/instance: {{ .root.Release.Name }}
app.kubernetes.io/component: {{ .component }}
{{- end }}

{{- /* Pod settings shared by every component. */ -}}
{{- define "toron.podDefaults" -}}
automountServiceAccountToken: false
enableServiceLinks: false
{{- with .Values.imagePullSecrets }}
imagePullSecrets:
  {{- toYaml . | nindent 2 }}
{{- end }}
{{- end }}

{{- define "toron.postgresqlHost" -}}
{{- printf "%s-postgresql" (include "toron.fullname" .) }}
{{- end }}

{{- /* Variable holding the password of the PostgreSQL owner, read from the existing Secret. */ -}}
{{- define "toron.postgresPasswordEnv" -}}
- name: POSTGRES_PASSWORD
  valueFrom:
    secretKeyRef:
      name: {{ .Values.postgresql.existingSecret }}
      key: postgres-password
{{- end }}

{{- /* Variable holding the password of the PowerSync replication role, read from the existing Secret. */ -}}
{{- define "toron.powersyncPasswordEnv" -}}
- name: POWERSYNC_DB_PASSWORD
  valueFrom:
    secretKeyRef:
      name: {{ .Values.postgresql.existingSecret }}
      key: powersync-password
{{- end }}
