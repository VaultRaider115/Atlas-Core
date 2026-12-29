# Atlas

API REST en Rust para gestión multi-tenant. Atlas-Core expone el CRUD administrativo y comparte la base PostgreSQL con Atlas-Tenant (Go), que es el servicio responsable de la autenticación, emisión/validación de JWT y resolución del contexto tenant (`organization` + `membership` + rol/permisos).

## Estado

**Implementado**

- CRUD administrativo de usuarios, roles globales, organizaciones, membresías, roles, permisos, relaciones rol-permiso, proyectos y tareas.
- Roles globales (`global_roles`) asignados a usuarios mediante `users.global_role_id`.
- Contraseñas con Argon2id sobre la contraseña normalizada a NFC, aplicando la política compartida de 15 a 128 caracteres Unicode.
- Correos cifrados con AES-256-GCM y búsqueda mediante índice ciego HMAC-SHA256.
- Validación de que el rol de una membresía pertenece a su organización.
- Estados de usuario normalizados a `Active`, `Pending` e `Inactive`.

**Trabajo posterior**

- Autenticación y autorización en Atlas-Core: no se emiten tokens, no se valida JWT y todos los endpoints administrativos son públicos. El login y la emisión de JWT pertenecen a Atlas-Tenant.
- Aislamiento RLS, transacciones, auditoría y migraciones versionadas.
- Pruebas de integración con PostgreSQL.

## Stack

Rust (edition 2024) · Axum 0.8 · SQLx 0.9 · PostgreSQL · Tokio

## Configuración

Variables en `.env` (excluido de Git):

| Variable | Descripción |
|---|---|
| `DATABASE_URL` | Cadena de conexión a PostgreSQL. |
| `AES_KEY` | Clave AES-256 en hexadecimal; 64 caracteres. |
| `HMAC_KEY` | Clave HMAC-SHA256 en hexadecimal; 64 caracteres. |

El esquema SQL no está versionado en el repositorio (`*.sql` está en `.gitignore`). Atlas-Core espera las tablas `global_roles`, `users`, `organization`, `membership`, `role`, `permission`, `role_permission`, `project` y `task`. El SQL de seed de roles globales y los refuerzos de integridad recomendados están en [docs/MIGRATIONS.md](docs/MIGRATIONS.md).

## Ejecución

```bash
cargo run
```

La API escucha en `0.0.0.0:8080`.

## Endpoints

| Método | Ruta | Acción |
|---|---|---|
| GET | `/api/health` | Estado del servicio (`OK`). |
| GET / POST | `/api/{recurso}` | Listar / crear. |
| GET / PATCH / DELETE | `/api/{recurso}/{id}` | Obtener / actualizar / eliminar. |

Recursos: `user`, `global-role`, `organization`, `membership`, `role`, `permission`, `role-permission`, `project`, `task`.

Notas:

- Atlas-Core no expone `/api/user/login`; el login y los JWT se gestionan en Atlas-Tenant.
- Las respuestas de escritura no tienen cuerpo; `POST` devuelve `201 Created` salvo en `user`, que devuelve `200 OK`. Los errores de la aplicación devuelven solo el código HTTP.
- `POST /api/user` acepta `global_role_id` opcional; si se omite, asigna el rol global `cliente`. El correo debe ser un correo simple válido (sin nombre visible ni espacios alrededor) y la contraseña debe tener entre 15 y 128 caracteres Unicode tras normalización NFC, igual que Atlas-Tenant.
- Los nombres de organización admiten hasta 120 caracteres; los de roles, permisos y roles globales hasta 80. La relación rol-permiso valida que rol y permiso pertenezcan a la misma organización.
- `users.status` solo admite `Active`, `Pending` e `Inactive`; si se omite o llega vacío en la creación se usa `Pending`.
- `DELETE /api/user/{id}` marca al usuario como `Inactive`. `DELETE /api/organization/{id}` pone `status = false`. El resto elimina la fila.
- `PATCH /api/user/{id}` recibe el mismo cuerpo que la creación; los campos vacíos no se modifican y `global_role_id` solo se cambia si viene informado.

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [API administrativa](docs/API.md)
- [Modelo de datos](docs/DATA-MODEL.md)
- [Migraciones y SQL de integridad](docs/MIGRATIONS.md)
- [Seguridad](docs/SECURITY.md)
- [Decisiones arquitectónicas](docs/decisions/)
