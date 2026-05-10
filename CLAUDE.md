# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Development Commands

```bash
# Start dev server with live reload
./mvnw quarkus:dev

# Run all tests
./mvnw test

# Run a single test class
./mvnw test -Dtest=AppointmentServiceTest

# Run code quality checks (Checkstyle, SpotBugs, PMD) without tests
./mvnw verify -DskipTests

# Package as JVM jar
./mvnw package

# Package as über-jar
./mvnw package -Dquarkus.package.jar.type=uber-jar
```

## Architecture Overview

This is a **Quarkus 3** REST API (not Spring Boot) using hexagonal architecture with CDI dependency injection.

**Layer structure** under `src/main/java/de/chronos_live/chronos_date_api/`:

- `presentation/` — JAX-RS REST resources (`@Path`), base path `/api/v2/`
- `application/` — Services, schedulers, reminder rule engine, port interfaces
- `domain/` — JPA/Panache entities and status enums
- `dto/` — Request/response DTOs
- `infrastructure/` — Port adapters (e.g., `WebPushAdapter`), Panache repositories
- `mapper/` — MapStruct mappers (entity ↔ DTO)
- `config/` — CDI producers and configuration classes
- `exception/` — Custom exceptions

**Key patterns:**
- Panache active-record ORM for entities; plain repositories (`PanacheRepository`) for complex queries
- MapStruct for all entity/DTO conversions — mappers use `@Mapper(componentModel = ManagedBean.class)` with Jakarta CDI (not Spring)
- CDI `@Event` for domain events (appointment created/moved/cancelled, group changes, etc.) — event classes live in `application/events/`
- Port interfaces in `application/ports/` decouple business logic from infrastructure (e.g., `NotificationPort`)
- `@Transactional` lives on the service layer, not repositories
- OIDC/Keycloak secures all endpoints; `@RolesAllowed` for authorization

**Notification system:**
- **Single extension point**: add a new notification type by implementing `NotificationDefinition<P>` —
  declares trigger pattern, audience, template, and channels in one place; the pipeline and
  orchestrator require no changes.

- **Three trigger patterns** via sealed `TriggerPattern`: `BeforeAppointment(offset)` schedules a
  `ScheduledNotification` row with a computed `fire_at`; `OnDomainEvent(eventClass)` dispatches
  immediately via CDI; `PeriodicDigest` collects the past 7 days and dispatches every Monday at 08:00.

- **Notification objects are materialized at creation time**, not evaluated on each scheduler tick —
  `fire_at = event_start − offset` is stored in `scheduled_notifications`; the scheduler only queries
  `WHERE status = 'PENDING' AND fire_at <= NOW()` using `SELECT FOR UPDATE SKIP LOCKED` for
  cluster-safe exactly-once pickup.

- **Rescheduled or cancelled appointments** trigger `cancelPendingByReferenceId()` followed by
  recreating future-only notifications; a `referenceVersion` field on each notification guards against
  the race condition where a notification enters `PROCESSING` before the cancel reaches it —
  the dispatcher marks it `SUPERSEDED` instead of sending.

- **Delivery is at-least-once** with idempotency key (`type + referenceId + fire_at`) preventing
  duplicates on retry; failed dispatches use exponential backoff (2ⁿ minutes) up to 5 attempts
  before transitioning to terminal state `FAILED`.

## Database

PostgreSQL with Flyway migrations in `src/main/resources/db/migration/`. New migrations follow the `V{major}.{minor}.{patch}__description.sql` naming convention.

## Testing

Follow TDD strictly for all new code:
1. Think about testability and test design first
2. Write the test (100% branch coverage of new code is required)
3. Do not modify the test after writing it
4. Implement the production code to make the test pass

Tests use `@QuarkusTest` + Mockito (`@InjectMock`) + `PanacheMock` for database mocking. No real database is needed for unit tests. AssertJ is used for assertions.

## CI/CD

GitHub Actions (`.github/workflows/ci.yml`): test → quality checks → semantic versioning → Docker image (GHCR) → deploy trigger. Master deploys to production; develop deploys to staging with short SHA tags.

## Required Environment Variables

All configuration uses env var substitution. Key variables: `AUTH_SERVER_BASE_URL`, `AUTH_SERVER_CLIENT_ID`, `AUTH_SERVER_CLIENT_SECRET`, `DB_URL`, `DB_USER`, `DB_PASSWORD`, `VAPID_MAILTO`, `VAPID_PUBLIC`, `VAPID_PRIVATE`.
