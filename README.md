# Admin Command Center

A real-time monitoring and control dashboard built with Gritton: live telemetry over WebSocket plus role-gated admin actions.

## Run

Set `PG_URL` to a Postgres database, then:

```bash
cargo run
```

Open http://127.0.0.1:8000. The migrations in `migrations/` run on startup; create an account at `/auth/register`.

## Pages and endpoints

- `/` — landing page
- `/dashboard` — live metrics and monitored services
- `/auth/login`, `/auth/register` — session auth and account provisioning
- `/api/live-telemetry` — WebSocket stream of active connections, blocked IPs, and worker latency (1s interval)
- `POST /api/admin/flush-counters` — Operator only; resets telemetry counters
- `POST /api/admin/emergency-shutdown` — Admin only; exits the process after 500ms

## How it works

- `AuthMiddleware` protects everything except static files, auth pages, the dashboard, and telemetry.
- A background worker polls each service in `monitored_services` every 30s and writes a heartbeat row.
- Passwords are bcrypt-hashed at cost 12; the dashboard embeds a CSRF token for admin POSTs.
- Each check logs latency (ms), HTTP status, status message, error details, and timestamp.
