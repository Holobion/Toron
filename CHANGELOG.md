# Changelog

## [0.1.2](https://github.com/Holobion/Toron/compare/v0.1.1...v0.1.2) (2027-01-02)


### Features

* **planning:** add the daily planning ritual and reminders ([#8](https://github.com/Holobion/Toron/issues/8)) ([f9974c0](https://github.com/Holobion/Toron/commit/f9974c04acdae8453d197f53c03b5d59383a284c))

## [0.1.1](https://github.com/Holobion/Toron/compare/v0.1.0...v0.1.1) (2027-01-02)


### Features

* **tasks:** plan the day with dates, priorities and a today view ([#5](https://github.com/Holobion/Toron/issues/5)) ([3e1e416](https://github.com/Holobion/Toron/commit/3e1e416d7de7e758bb725dd7edaf2cf9a7b63a34))

## 0.1.0 (2027-01-01)


### Features

* **agent:** add Methodical User Story Agent documentation ([6b2b97e](https://github.com/Holobion/Toron/commit/6b2b97e136abd2e5722a8f447dec8ff64c7c8630))
* **auth:** Account sign-up and sign-in ([4035e6a](https://github.com/Holobion/Toron/commit/4035e6ae87d08d0266fcd8b3eb769f0bec7de74a))
* **auth:** Ed25519 signing key and JWKS endpoint ([739cb9c](https://github.com/Holobion/Toron/commit/739cb9c4821cb5daddd7c24e588bf7b0dc35e7d4))
* **auth:** Frontend sign-up, sign-in and sign-out ([3e3e4ed](https://github.com/Holobion/Toron/commit/3e3e4eddf28f3f416b3b52c9903561182ae149de))
* **auth:** Protect the write API and isolate users ([a9460d1](https://github.com/Holobion/Toron/commit/a9460d18a3947fb9fbd358af1427d7639d6a6501))
* **auth:** Rotating refresh tokens ([4278d62](https://github.com/Holobion/Toron/commit/4278d6238d25521915564633815afee210bd20c2))
* **backend:** Core database schema with SQLx migrations ([650a96a](https://github.com/Holobion/Toron/commit/650a96a8f619d107bac93ceb894e753ef7090b06))
* **backend:** Layer the backend into domain, services and repositories ([613e626](https://github.com/Holobion/Toron/commit/613e6262c672bc5a7a6aaaccb622518ddeb7af49))
* **backend:** Typed configuration and health endpoint ([26ff8f1](https://github.com/Holobion/Toron/commit/26ff8f1c8e22a97a6c4e367cfa95fdee75283fd8))
* **backend:** Write API for tasks and contributions ([2fe2692](https://github.com/Holobion/Toron/commit/2fe269236e20ea33290462f13c6c1ec708f59630))
* **db:** Prepare PostgreSQL for PowerSync replication ([035c08b](https://github.com/Holobion/Toron/commit/035c08b0100b6956eaf67fbe3500aecdb4743487))
* **deploy:** Helm chart for Kubernetes ([c2894df](https://github.com/Holobion/Toron/commit/c2894df607e6bda69095ee9c29eb6fbc2e5cfead))
* **domain:** Add typed task values, injected id generator and clock ([cd41a14](https://github.com/Holobion/Toron/commit/cd41a14b9cf742cf38d2ecec2039d1d9b4d1bcd8))
* **storage:** Persist tasks and activity entries in localStorage ([3167d16](https://github.com/Holobion/Toron/commit/3167d16ce5ae44af649cd483b674a6a2f177edbf))
* **sync:** Configure the PowerSync service (story 4.2) ([1bcbadd](https://github.com/Holobion/Toron/commit/1bcbadd5b2886b67a396c98182035458b28f3fb6))
* **sync:** Import data saved by earlier browser storage (story 4.6) ([41a562e](https://github.com/Holobion/Toron/commit/41a562e654014530fee5732a9da13c3c683cc9e5))
* **sync:** PowerSync repositories, upload queue and live updates (stories 4.3-4.5) ([a3aadb8](https://github.com/Holobion/Toron/commit/a3aadb82020532e5ca709ffe948a6856ca1ffba9))
* **sync:** Sync status indicator and offline end-to-end tests (story 4.7) ([5c0c1a3](https://github.com/Holobion/Toron/commit/5c0c1a37041662039526fa90454610c90e28e049))
* **ui:** Add an activity log to each task ([c5b60bb](https://github.com/Holobion/Toron/commit/c5b60bb45cf2bcfdcebcad33eba60e9ef6626f74))
* **ui:** Add quick task capture ([087e831](https://github.com/Holobion/Toron/commit/087e831a8690656cd11591ccbc6734673754de1a))
* **ui:** Add task detail view ([ff4c0fa](https://github.com/Holobion/Toron/commit/ff4c0fa59e00ae451c6212a4cff27c45407f8128))
* **ui:** Calm home view with status filters ([8ec30bf](https://github.com/Holobion/Toron/commit/8ec30bf981b538e22a7e8d70d1c4b54afbbdb5a6))
* **ui:** Capture new tasks in the backlog ([8868574](https://github.com/Holobion/Toron/commit/886857417cdccdc5c308d509a0c6283881f8ca00))
* **ui:** Change a task's status ([853badb](https://github.com/Holobion/Toron/commit/853badbabaefd54ff37d76d7d25fa44612e8028f))
* **ui:** Delete a task with a confirmation step ([2344584](https://github.com/Holobion/Toron/commit/23445844c7dbbd2e4b315b4e3be3ad059853216a))
* **ui:** Edit a task's title and description ([1af6933](https://github.com/Holobion/Toron/commit/1af69335dfcab53c4df2b29fd54533dacf24aed9))
* **ui:** Give the task detail view its own route ([b0f224e](https://github.com/Holobion/Toron/commit/b0f224e243d2973346adcac7724b8bd8cef09d0b))
* **ui:** Share task state through a Dioxus context ([5fdfff5](https://github.com/Holobion/Toron/commit/5fdfff561d5feefb961eb0dd8e12ea81fb581aa3))


### Bug Fixes

* **auth:** Harden refresh tokens and the Compose backend port ([88ba81b](https://github.com/Holobion/Toron/commit/88ba81bf0723a71c0b9f2ca571d3a3ae1bc4eafa))
* **db:** Align the replication role with the PowerSync setup guide ([e7b8e84](https://github.com/Holobion/Toron/commit/e7b8e842d2be1885a97c1a918f214d18ae191dc4))
* **docker:** Resolve dev port conflict and pin PowerSync image ([5c4b0d0](https://github.com/Holobion/Toron/commit/5c4b0d0092b8a661ccda6c433a545b143abcd3dd))
* **sync:** Fall back to a dedicated worker and revalidate PowerSync assets ([cb394b5](https://github.com/Holobion/Toron/commit/cb394b5efd54f98595bb06e52c3635fe4c33d2d3))
* **ui:** Satisfy the clippy byte_char_slices lint ([b04790a](https://github.com/Holobion/Toron/commit/b04790a9ba102b48be0af322302989842f66aeef))
