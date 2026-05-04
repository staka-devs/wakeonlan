# wakeonlan

[![Backend CI](https://github.com/staka-devs/wakeonlan/actions/workflows/backend.yml/badge.svg)](https://github.com/staka-devs/wakeonlan/actions/workflows/backend.yml)
[![Frontend CI](https://github.com/staka-devs/wakeonlan/actions/workflows/frontend.yml/badge.svg)](https://github.com/staka-devs/wakeonlan/actions/workflows/frontend.yml)
[![CD](https://github.com/staka-devs/wakeonlan/actions/workflows/cd.yml/badge.svg)](https://github.com/staka-devs/wakeonlan/actions/workflows/cd.yml)

A web-based Wake-on-LAN manager. Wake up machines on your LAN from a browser. The project is split into a Rust backend and a React frontend.

> 日本語版は [README_ja-JP.md](README_ja-JP.md) を参照してください。

## Overview

wakeonlan lets you register machines by MAC address and send Wake-on-LAN magic packets to them from any browser. It also tracks ping-based online status and keeps a history of wake attempts.

### Features

- **Machine management** — register, edit, and delete machines with name, MAC address, broadcast address, WoL port, and optional description
- **Wake-on-LAN** — send a UDP magic packet to power on a registered machine
- **Status check** — ICMP ping against `check_host` to show online/offline status in real time
- **Wake history** — records success/failure of each wake attempt; browse the last 100 entries
- **i18n** — UI available in English and Japanese

### Stack

| Layer | Technology |
|---|---|
| Frontend | React 19 + TypeScript + Vite + Tailwind CSS |
| Backend | Rust + Axum + SeaORM |
| Database | PostgreSQL 16 |
| Container | Docker Compose |

### Architecture

```mermaid
flowchart LR
    Browser(["Browser<br/>port 8082"])
    Backend["Backend (Rust/Axum)<br/>port 8081"]
    DB[("PostgreSQL<br/>port 5433")]
    Machines(["LAN Machines"])

    Browser -->|HTTP REST| Backend
    Backend -->|SeaORM / SQL| DB
    Backend -->|UDP magic packet| Machines
    Backend -.->|ICMP ping| Machines
```

The backend runs with `network_mode: host` so WoL packets can reach machines across host-level networks such as Tailscale.

## Quick start

```bash
docker compose up -d
```

Then open `http://localhost:8082` in your browser.

## Tests

### Backend

Run the regular backend test suite:

```bash
cd backend
cargo test
```

This covers domain validation, application use cases, HTTP handlers, and router-level behavior.

### Frontend

Run the frontend component and API tests:

```bash
cd frontend
npm run test:run
```

Build verification:

```bash
cd frontend
npm run build
```

### Repository Integration Tests

Repository tests use a real PostgreSQL instance, but they do not write into the main application database and then delete rows.

Instead, each test:

1. Connects to PostgreSQL using `TEST_DATABASE_URL` or `DATABASE_URL`
2. Creates a dedicated temporary database just for that test
3. Runs migrations against that temporary database
4. Executes the repository test
5. Drops the whole temporary database with `DROP DATABASE ... WITH (FORCE)`

If setup fails after the temporary database is created, the test code performs best-effort cleanup before returning the error.

Start PostgreSQL first, for example with the database service from docker compose:

```bash
docker compose up -d db
```

Then run the opt-in repository tests:

```bash
cd backend
cargo test -- --ignored
```

By default these tests expect PostgreSQL on `127.0.0.1:5433`, which matches [docker-compose.yml](docker-compose.yml). You can override that with `TEST_DATABASE_URL`.
