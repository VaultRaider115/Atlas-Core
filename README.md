# Atlas

API REST en Rust para gestión multi-tenant, con aislamiento de datos por organización y autorización basada en roles y permisos.

## Estado

El repositorio está terminado. La arquitectura y el diseño de software están completos.

**Implementado**

- CRUD administrativo de usuarios, organizaciones, membresías, roles, permisos, proyectos y tareas.
- Contraseñas con Argon2id.
- Correos cifrados con AES-256-GCM y búsqueda mediante índice ciego HMAC-SHA256.

**Trabajo posterior**

- Autenticación y autorización: no se emiten tokens y todos los endpoints son públicos.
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

El esquema SQL no está versionado en el repositorio (`*.sql` está en `.gitignore`). El código espera las tablas `users`, `organization`, `membership`, `role`, `permission`, `project` y `task`.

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

Recursos: `user`, `organization`, `membership`, `role`, `permission`, `project`, `task`.

Notas:

- Las respuestas de escritura no tienen cuerpo; `POST` devuelve `201 Created` salvo en `user`, que devuelve `200 OK`. Los errores de la aplicación devuelven solo el código HTTP.
- `DELETE /api/user/{id}` marca al usuario como `Inactive`. `DELETE /api/organization/{id}` pone `status = false`. El resto elimina la fila.
- `PATCH /api/user/{id}` recibe el mismo cuerpo que la creación; los campos vacíos no se modifican.

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [API administrativa](docs/API.md)
- [Modelo de datos](docs/DATA-MODEL.md)
- [Seguridad](docs/SECURITY.md)
- [Decisiones arquitectónicas](docs/decisions/)
