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
- Validación de JWT HS256 emitidos por Atlas-Tenant (`Authorization: Bearer`) con `JWT_KEY`, validando firma, `alg`, `typ`, `sub` y `exp`; solo el rol global `superadmin`/`admin` del claim `role` accede al CRUD administrativo (`403` para el resto).
- Contexto RLS por solicitud: transacción PostgreSQL con `app.current_user_id`, `app.current_organization_id` y `app.is_superadmin` establecidos con alcance local, usando el rol `atlas_app` (sin `BYPASSRLS`).

**Trabajo posterior**

- El login y la emisión de JWT siguen siendo de Atlas-Tenant.
- Auditoría, pruebas de integración y migraciones versionadas en el repositorio.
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
| `JWT_KEY` | Clave HS256 compartida con Atlas-Tenant en hexadecimal; 64 caracteres. |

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

- Todas las rutas `/api/*` excepto `/api/health` requieren `Authorization: Bearer <jwt>` emitido por Atlas-Tenant con rol global `superadmin`/`admin` (`401` sin token válido, `403` para otros roles). La organización activa se indica opcionalmente con `X-Atlas-Organization-Id` (UUID); RLS valida la membresía contra la base. Cada solicitud ejecuta su operación en una transacción con el contexto RLS local y la confirma solo si la respuesta es exitosa.
- Atlas-Core no expone `/api/user/login`; el login y la emisión de los JWT se gestionan en Atlas-Tenant.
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
