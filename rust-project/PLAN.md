# TaskForge API — Industry-Standard Rust Backend Roadmap

একটি সহজ ডোমেইন (**Team Projects & Tasks**) ব্যবহার করে **Production-Grade Rust Backend System** (Authentication, RBAC/Permission Management, Middleware, Observability, Testing & Docker) শেখা ও তৈরির পূর্ণাঙ্গ প্ল্যান।

> **কিভাবে এই ফাইলটি ব্যবহার করবে:**  
> প্রতিটি কাজ শেষ হলে `- [ ]` এর বদলে `- [x]` করে রাখবে। এতে এক নজরে বুঝতে পারবে প্রজেক্টের কতটুকু শেষ হলো আর কতটুকু বাকি আছে।

---

## ১. টেক স্ট্যাক ও তোমার ব্যাকগ্রাউন্ডের সাথে তুলনা

| কাজের ধরন | Django / NestJS | আমাদের Rust Stack | কেন এটি ব্যবহার করছি |
| :--- | :--- | :--- | :--- |
| **Async Runtime** | `asyncio` / Node.js (`libuv`) | `tokio` | ইন্ডাস্ট্রি-স্ট্যান্ডার্ড async ইঞ্জিন |
| **Web Framework** | Django / NestJS / FastAPI | `axum` + `tower` | হাই-পারফরম্যান্স, টাইপ-সেইফ ও ক্লিন মিডলওয়্যার |
| **Database & Migration** | Django ORM / TypeORM / Prisma | `sqlx` (PostgreSQL বা SQLite) | Compile-time SQL চেক ও async pooling |
| **Validation & JSON** | DRF / Pydantic / `class-validator` | `serde` + `validator` | জিরো-কপি ফাস্ট serialization ও validation |
| **Password Hashing** | Django `PBKDF2` / `bcrypt` | `argon2` | আধুনিক ও সবচেয়ে নিরাপদ পাসওয়ার্ড হ্যাশিং |
| **JWT Auth** | `SimpleJWT` / `@nestjs/jwt` | `jsonwebtoken` | Stateless Access + Stateful Refresh Token |
| **Logging & Tracing** | Python `logging` / Winston | `tracing` + `tracing-subscriber` | Structured JSON logging & Request-ID ট্র্যাকিং |
| **Error Handling** | DRF Exceptions / Nest Filters | `thiserror` + `IntoResponse` | ডোমেইন এরর থেকে অটোমেটিক ক্লিন JSON রেসপন্স |

---

## ২. প্রজেক্টের ফোল্ডার স্ট্রাকচার (Modular Architecture)

NestJS-এর Modules বা Django-র Apps-এর মতো প্রতিটি ফিচার আলাদা মডিউলে থাকবে:

```text
rust-project/
├── Cargo.toml                  # Dependencies & project metadata
├── .env.example                # Environment variables template
├── docker-compose.yml          # PostgreSQL + (Optional Redis)
├── Dockerfile                  # Multi-stage production Docker build
├── migrations/                 # SQLx database migration files
├── src/
│   ├── main.rs                 # Entrypoint, server startup & graceful shutdown
│   ├── lib.rs                  # App router builder (testing-এও ব্যবহার হবে)
│   ├── config/                 # Environment config loader (12-factor app)
│   ├── error/                  # Unified AppError & HTTP IntoResponse mapping
│   ├── state.rs                # Shared AppState (DB pool, Config, etc.)
│   ├── middleware/             # Request-ID, Auth guard, Permission guard, Rate limit
│   └── modules/
│       ├── health/             # /health ও /ready endpoints
│       ├── auth/               # Register, Login, Refresh, Logout, /me
│       ├── users/              # User profile & user management
│       ├── rbac/               # Roles, Permissions & Role assignment
│       ├── projects/           # Project CRUD & Project membership
│       ├── tasks/              # Task CRUD, filtering, status transitions
│       └── audit/              # Important action audit logging
└── tests/                      # End-to-end HTTP Integration tests
```

---

## ৩. ডাটাবেজ ডিজাইন (এক নজরে)

* **`users`** — `id`, `email`, `password_hash`, `full_name`, `is_active`, `created_at`
* **`roles`** — `id`, `name` (`admin`, `manager`, `member`, `viewer`), `description`
* **`permissions`** — `id`, `code` (যেমন: `project:create`, `task:delete`, `rbac:manage`)
* **`role_permissions`** — Role এবং Permission-এর Many-to-Many সম্পর্ক
* **`user_roles`** — User এবং Role-এর Many-to-Many সম্পর্ক
* **`refresh_tokens`** — `id`, `user_id`, `token_hash`, `expires_at`, `revoked_at`
* **`projects`** — `id`, `name`, `description`, `owner_id`, `created_at`
* **`tasks`** — `id`, `project_id`, `title`, `description`, `status`, `assignee_id`, `created_by`, `created_at`
* **`audit_logs`** — `id`, `actor_id`, `action`, `resource_type`, `resource_id`, `metadata`, `created_at`

---

## ৪. ধাপে ধাপে কাজের তালিকা (Phase-by-Phase Roadmap)

### Phase 0: প্রজেক্ট সেটআপ ও টুলিং
**উদ্দেশ্য:** একটি পরিচ্ছন্ন ও রান করার উপযোগী Rust প্রজেক্ট এনভায়রনমেন্ট তৈরি করা।
- [ ] `cargo init` দিয়ে প্রজেক্ট শুরু করা এবং `Cargo.toml`-এ মূল crates যুক্ত করা
- [ ] `.env.example` এবং `config` মডিউল তৈরি (PORT, DATABASE_URL, JWT_SECRET)
- [ ] ডাটাবেজ সেটআপ (PostgreSQL via Docker Compose অথবা SQLite) ও `sqlx-cli` সেটআপ
- [ ] `tracing` দিয়ে Structured Logging ও প্রথম `/health` endpoint চালু করা
- [ ] **Definition of Done:** `cargo run` দিলে সার্ভার চালু হবে এবং `GET /health` থেকে `200 OK` JSON পাওয়া যাবে।

---

### Phase 1: Core Infrastructure (Error Handling, State & Middleware Foundation)
**উদ্দেশ্য:** Django/NestJS-এর মতো গ্লোবাল এরর হ্যান্ডলিং ও মিডলওয়্যার পাইপলাইন তৈরি।
- [ ] `AppError` enum তৈরি (`thiserror`) — যেমন: `Unauthorized`, `Forbidden`, `NotFound`, `ValidationError`, `Conflict`, `Internal`
- [ ] `AppError`-এর জন্য `axum::response::IntoResponse` ইমপ্লিমেন্ট করা (যাতে সব এরর একই JSON ফরম্যাটে রিটার্ন করে)
- [ ] `AppState` তৈরি (`PgPool`/`SqlitePool`, `Config` শেয়ার করার জন্য)
- [ ] Request-ID ও HTTP Request/Response Tracing Middleware যুক্ত করা (`tower-http`)
- [ ] CORS ও Graceful Shutdown (`tokio::signal`) যুক্ত করা
- [ ] **Definition of Done:** যেকোনো ভুল রাউট বা এরর ক্লিন JSON রেসপন্স দেবে এবং প্রতিটি রিকোয়েস্টের লগে `request_id` দেখা যাবে।

---

### Phase 2: Database Schema & Migrations
**উদ্দেশ্য:** টাইপ-সেইফ ডাটাবেজ লেয়ার ও ইনিশিয়াল রোল-পারমিশন সিডিং।
- [ ] `users`, `roles`, `permissions`, `role_permissions`, `user_roles` টেবিলের Migration লেখা
- [ ] `refresh_tokens`, `projects`, `tasks`, `audit_logs` টেবিলের Migration লেখা
- [ ] Startup বা CLI Seed স্ক্রিপ্ট: ডিফল্ট ৪টি রোল (`admin`, `manager`, `member`, `viewer`) ও বেসিক পারমিশন ডাটাবেজে ইনসার্ট করা
- [ ] **Definition of Done:** মাইগ্রেশন রান করলে সব টেবিল তৈরি হবে এবং ডিফল্ট রোল-পারমিশন ডাটাবেজে থাকবে।

---

### Phase 3: Authentication Module (`auth`)
**উদ্দেশ্য:** নিরাপদ ইউজার রেজিস্ট্রেশন, লগইন এবং টোকেন ম্যানেজমেন্ট।
- [ ] `POST /api/v1/auth/register` — ইনপুট validation (`validator`) + `argon2` পাসওয়ার্ড হ্যাশিং + ডিফল্ট `member` রোল অ্যাসাইন
- [ ] `POST /api/v1/auth/login` — পাসওয়ার্ড ভেরিফিকেশন + JWT Access Token (short-lived) + Refresh Token (DB-তে হ্যাশ করে সংরক্ষণ)
- [ ] `POST /api/v1/auth/refresh` — Refresh Token rotation (পুরোনো টোকেন revoke করে নতুন টোকেন ইস্যু)
- [ ] `POST /api/v1/auth/logout` — Refresh Token revoke করা
- [ ] `AuthMiddleware` / `CurrentUser` Extractor তৈরি (`Authorization: Bearer <token>` ভেরিফাই করে হ্যান্ডলারে ইউজার আইডি ও রোল পাস করা)
- [ ] `GET /api/v1/auth/me` — লগইন করা ইউজারের তথ্য দেখা
- [ ] **Definition of Done:** রেজিস্টার, লগইন, টোকেন রিফ্রেশ এবং `/me` এন্ডপয়েন্ট সঠিকভাবে কাজ করবে; ভুল/মেয়াদোত্তীর্ণ টোকেনে `401` আসবে।

---

### Phase 4: Authorization & Permission Management (`rbac`)
**উদ্দেশ্য:** ডায়নামিক রোল ও পারমিশন কন্ট্রোল (Django Groups/Permissions-এর মতো)।
- [ ] Permission Guard / Middleware তৈরি (`require_permission("task:delete")` প্যাটার্ন)
- [ ] `GET /api/v1/rbac/roles` ও `GET /api/v1/rbac/permissions` — সব রোল ও পারমিশন দেখা
- [ ] `POST /api/v1/rbac/roles` — অ্যাডমিন কর্তৃক নতুন রোল তৈরি (`rbac:manage` পারমিশন লাগবে)
- [ ] `PUT /api/v1/rbac/users/{id}/roles` — কোনো ইউজারকে রোল অ্যাসাইন বা পরিবর্তন করা
- [ ] **Definition of Done:** পারমিশন না থাকলে ইউজার `403 Forbidden` পাবে, এবং অ্যাডমিন রোল পরিবর্তন করলে সাথে সাথে অ্যাক্সেস আপডেট হবে।

---

### Phase 5: Core Business Modules (`projects` & `tasks`)
**উদ্দেশ্য:** Clean Architecture (`routes` → `service` → `repository`) মেনে আসল ফিচার তৈরি।
- [ ] **Projects:** `POST /api/v1/projects`, `GET /api/v1/projects`, `GET /api/v1/projects/{id}`, `DELETE /api/v1/projects/{id}`
- [ ] **Tasks:** `POST /api/v1/projects/{id}/tasks`, `GET /api/v1/projects/{id}/tasks` (status ও assignee ফিল্টারিংসহ)
- [ ] **Task Update & Ownership Check:** `PATCH /api/v1/tasks/{id}` (Manager যেকোনো টাস্ক, আর Member শুধু নিজের টাস্কের স্ট্যাটাস বদলাতে পারবে)
- [ ] **Task Delete:** `DELETE /api/v1/tasks/{id}` (`task:delete` পারমিশন চেক)
- [ ] **Definition of Done:** প্রতিটি এন্ডপয়েন্টে রোল ও পারমিশন অনুযায়ী অ্যাক্সেস নিয়ন্ত্রিত থাকবে।

---

### Phase 6: Audit Log & Rate Limiting (Production Hardening)
**উদ্দেশ্য:** সিস্টেমকে প্রোডাকশন ও মাইক্রোসার্ভিসের উপযোগী করা।
- [ ] `AuditService` তৈরি — রোল পরিবর্তন, প্রজেক্ট ডিলিট বা টাস্ক ডিলিট হলে `audit_logs` টেবিলে রেকর্ড লেখা
- [ ] `GET /api/v1/audit-logs` — শুধু `admin` দেখতে পারবে
- [ ] Rate Limiting Middleware যুক্ত করা (বিশেষ করে `/auth/login` ও পাবলিক API-এর জন্য)
- [ ] `/ready` endpoint-এ ডাটাবেজ কানেকশন (`SELECT 1`) চেক যুক্ত করা
- [ ] **Definition of Done:** গুরুত্বপূর্ণ অ্যাকশনগুলোর অডিট ট্রেইল ডাটাবেজে সেভ হবে এবং অতিরিক্ত রিকোয়েস্টে `429 Too Many Requests` রিটার্ন করবে।

---

### Phase 7: Automated Testing (Unit + Integration Tests)
**উদ্দেশ্য:** কোডের নির্ভরযোগ্যতা নিশ্চিত করা।
- [ ] Unit Tests: Password hashing, JWT generation/verification, Permission logic
- [ ] Integration Test Helper: প্রতিটি টেস্টের জন্য ক্লিন টেস্ট ডাটাবেজ ও HTTP টেস্ট ক্লায়েন্ট সেটআপ
- [ ] End-to-End Test Cases: Register → Login → Create Project → Permission Denied (`403`) → Role Upgrade → Allowed (`200`)
- [ ] **Definition of Done:** `cargo test` চালালে সব ইউনিট ও ইন্টিগ্রেশন টেস্ট পাস করবে।

---

### Phase 8: Packaging, Documentation & Microservice Readiness
**উদ্দেশ্য:** প্রজেক্ট ডিপ্লয় ও পোর্টফোলিও/মাইক্রোসার্ভিসে ব্যবহারের জন্য প্রস্তুত করা।
- [ ] Multi-stage `Dockerfile` তৈরি (ছোট ও নিরাপদ প্রোডাকশন ইমেজ)
- [ ] `utoipa` (Swagger/OpenAPI UI) যুক্ত করা (ঐচ্ছিক কিন্তু API ডকুমেন্টেশনের জন্য দারুণ)
- [ ] `README.md` আপডেট (Setup নির্দেশনা, API ডকুমেন্টেশন, Architecture ডায়াগ্রাম)
- [ ] **Definition of Done:** `docker compose up` দিয়ে পুরো সিস্টেম ও ডাটাবেজ একসাথে রান করা যাবে।

---

## ৫. প্রোগ্রেস ট্র্যাকার (Summary)

| Phase | নাম | স্ট্যাটাস |
| :--- | :--- | :--- |
| Phase 0 | প্রজেক্ট সেটআপ ও টুলিং | ⬜ বাকি আছে |
| Phase 1 | Core Infrastructure (Error, State, Middleware) | ⬜ বাকি আছে |
| Phase 2 | Database Schema & Migrations | ⬜ বাকি আছে |
| Phase 3 | Authentication Module | ⬜ বাকি আছে |
| Phase 4 | Authorization & RBAC Module | ⬜ বাকি আছে |
| Phase 5 | Projects & Tasks Modules | ⬜ বাকি আছে |
| Phase 6 | Audit Log & Rate Limiting | ⬜ বাকি আছে |
| Phase 7 | Automated Testing | ⬜ বাকি আছে |
| Phase 8 | Docker & Documentation | ⬜ বাকি আছে |
