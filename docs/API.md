# API administrativa de Atlas

Atlas-Core expone un CRUD administrativo para gestionar usuarios, organizaciones, membresías, roles, permisos, proyectos y tareas. Son operaciones de administración sobre los registros; no forman parte de los flujos de uso final de la aplicación. Core no emite tokens: valida JWT HS256 emitidos por Atlas-Tenant usando `JWT_KEY` y exige rol global `superadmin`/`admin` (`403` para otros roles). Todas las rutas `/api/*` excepto `/api/health` requieren:

| Cabecera | Obligatoria | Descripción |
|---|---|---|
| `Authorization` | Sí | `Bearer <jwt>` HS256 válido y no expirado (`401` si falta, tiene firma inválida, `alg`/`typ` incorrectos, `sub` inválido o expiró). |
| `X-Atlas-Organization-Id` | No | UUID de la organización activa (`400` si es inválido). RLS valida que el usuario tenga membresía activa en ella. |

El token debe tener `alg: "HS256"`, `typ: "JWT"`, `sub` con el UUID del usuario, `exp` futuro y `role` igual a `superadmin` o `admin`; cualquier otro rol recibe `403 Forbidden`. Cada solicitud abre una transacción PostgreSQL, fija `app.current_user_id`, `app.current_organization_id` y `app.is_superadmin` con alcance local (`set_config(..., true)`), y la confirma o revierte según el resultado. PostgreSQL aplica RLS con el rol `atlas_app`.

Atlas-Core no expone `POST /api/user/login` ni ningún otro endpoint de autenticación. Las contraseñas se almacenan con Argon2id usando la misma política que Atlas-Tenant: UTF-8 válido, normalización NFC y entre 15 y 128 caracteres Unicode.

## Problema que resuelve

Atlas guarda datos de varias organizaciones en una misma base. Esta API permite crear, consultar, modificar y eliminar las entidades relacionadas sin acceso directo a PostgreSQL. Valida la identidad mediante JWT y aplica aislamiento por organización con RLS; la autorización fina basada en permisos por rol sigue pendiente.

## 1. Convenciones

- URL base: `http://localhost:8080`.
- Cuerpos y respuestas en JSON. Los `POST` y `PATCH` requieren `Content-Type: application/json`.
- Los identificadores son UUID.
- Las rutas de detalle usan `/{id}`.
- Los errores de la aplicación devuelven solo el código HTTP, sin cuerpo.

| Operación | Código de éxito | Cuerpo |
|---|---|---|
| `GET /api/{recurso}` | `200 OK` | Array de recursos. |
| `GET /api/{recurso}/{id}` | `200 OK` | Recurso. |
| `POST /api/{recurso}` | `201 Created` | Vacío. |
| `PATCH /api/{recurso}/{id}` | `200 OK` | Vacío. |
| `DELETE /api/{recurso}/{id}` | `200 OK` | Vacío. |

`POST /api/user` es la excepción: devuelve `200 OK`.

Errores:

| Código | Causa |
|---|---|
| `400 Bad Request` | Datos inválidos, campos vacíos, correo inválido, nombre demasiado largo, PATCH sin campos, contraseña fuera de política, estado inválido, rol de membresía o combinación rol-permiso de otra organización, referencia inexistente (FK), JSON mal formado o UUID inválido en la ruta. |
| `401 Unauthorized` | Falta el token, es inválido, tiene firma incorrecta o expiró. |
| `403 Forbidden` | El token es válido pero el rol global no es `superadmin`/`admin`. |
| `404 Not Found` | El recurso no existe. |
| `409 Conflict` | Violación de unicidad: nombre de organización, correo de usuario, nombre de rol/permiso dentro de una organización o membresía duplicada. |
| `415 Unsupported Media Type` | Falta `Content-Type: application/json`. |
| `422 Unprocessable Entity` | JSON válido con campos faltantes o de tipo incorrecto. |
| `500 Internal Server Error` | Error de base de datos o de criptografía. |

Los errores de la aplicación devuelven solo el código. Los rechazos de extracción de Axum (`400`, `415`, `422`) pueden incluir un texto explicativo en el cuerpo.

Los listados no tienen filtros ni paginación: devuelven todas las filas.

## 2. Endpoints

| Recurso | Ruta base | Crear | Actualizar | Eliminar |
|---|---|---|---|---|
| Usuarios | `/api/user` | `POST /` | `PATCH /{id}` | `DELETE /{id}` (baja lógica) |
| Roles globales | `/api/global-role` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
| Organizaciones | `/api/organization` | `POST /` | `PATCH /{id}` | `DELETE /{id}` (suspensión) |
| Membresías | `/api/membership` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
| Roles | `/api/role` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
| Permisos | `/api/permission` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
| Relaciones rol-permiso | `/api/role-permission` | `POST /` | `PATCH /{role_id}/{permission_id}` | `DELETE /{role_id}/{permission_id}` |
| Proyectos | `/api/project` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
| Tareas | `/api/task` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |

## 3. Health

`GET /api/health` devuelve `200 OK` con el texto `OK`. La respuesta no es JSON.

## 4. Usuarios

Respuesta:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "email": "user@example.com",
  "first_name": "Ada",
  "last_name": "Lovelace",
  "created_by": null,
  "global_role_id": "3fa85f64-5717-4562-b3fc-2c963f66afaa",
  "global_role": "cliente"
}
```

El listado y el detalle devuelven `global_role_id` y el nombre del rol global en `global_role`. No devuelven `status`.

### Crear: `POST /api/user`

```json
{
  "email": "user@example.com",
  "password": "una contraseña suficientemente larga",
  "first_name": "Ada",
  "last_name": "Lovelace",
  "status": "Active",
  "created_by": "3fa85f64-5717-4562-b3fc-2c963f66afa7",
  "global_role_id": "3fa85f64-5717-4562-b3fc-2c963f66afab"
}
```

`email`, `password`, `first_name`, `last_name` y `status` son obligatorios. `created_by` y `global_role_id` son opcionales. El `email` debe ser una dirección simple válida como la que acepta Atlas-Tenant: sin nombre visible, sin espacios alrededor y sin usuario/dominio vacíos; `first_name` y `last_name` no pueden estar vacíos. Si `status` llega vacío se guarda como `Pending`; si viene informado debe ser `Active`, `Pending` o `Inactive` (se acepta mayúsculas/minúsculas y se guarda la forma canónica). Si `global_role_id` se omite se usa el rol global `cliente`; si se informa debe existir en `global_roles`, de lo contrario devuelve `400`. Los roles globales base `superadmin` y `cliente` deben existir en la base (ver [MIGRATIONS.md](MIGRATIONS.md)).

La contraseña debe ser UTF-8 válido, tener entre 15 y 128 caracteres Unicode contados sobre su forma NFC y se hashea con Argon2id usando el string NFC. El email se cifra con AES-256-GCM (nonce de 12 bytes || ciphertext || tag, hex minúscula) y se indexa con HMAC-SHA256 (hex minúscula). Un email duplicado devuelve `409 Conflict`.

### Actualizar: `PATCH /api/user/{id}`

Usa el mismo cuerpo que la creación. Los campos con string vacío no se modifican. `global_role_id` solo se cambia si viene informado y, al igual que en la creación, se valida que exista en `global_roles`; si se omite, el rol global actual permanece igual. Si se envía una contraseña no vacía se valida y normaliza con la misma política; un `status` informado debe ser uno de los valores permitidos.

### Eliminar: `DELETE /api/user/{id}`

Marca `status = 'Inactive'` (baja lógica); no borra la fila.

## 5. Organizaciones

Respuesta:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "name": "Acme",
  "status": true
}
```

### Crear: `POST /api/organization`

```json
{
  "name": "Acme",
  "status": true
}
```

`name` es obligatorio. `status` es opcional y vale `true` por defecto.

### Actualizar: `PATCH /api/organization/{id}`

```json
{
  "name": "Acme Corp",
  "status": false
}
```

Ambos campos son opcionales, pero hay que enviar al menos uno. Un nombre duplicado devuelve `409`.

### Eliminar: `DELETE /api/organization/{id}`

Pone `status = false` para suspender la organización; no borra la fila.

## 6. Membresías

Respuesta:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "user_id": "3fa85f64-5717-4562-b3fc-2c963f66afa7",
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "role_id": "3fa85f64-5717-4562-b3fc-2c963f66afa9"
}
```

### Crear: `POST /api/membership`

```json
{
  "user_id": "3fa85f64-5717-4562-b3fc-2c963f66afa7",
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "role_id": "3fa85f64-5717-4562-b3fc-2c963f66afa9"
}
```

Las tres claves son obligatorias. El `role_id` debe existir y pertenecer a la misma `organization_id` de la membresía; de lo contrario devuelve `400`. La combinación `(user_id, organization_id)` es única (`409` si se repite); un usuario puede tener membresías en varias organizaciones.

### Actualizar: `PATCH /api/membership/{id}`

Acepta `user_id`, `organization_id` y `role_id`, todos opcionales. Hay que enviar al menos uno. Después de aplicar los cambios se valida que el rol pertenezca a la organización resultante de la membresía.

### Eliminar: `DELETE /api/membership/{id}`

Borra la fila.

## 7. Roles globales (`global_roles`)

CRUD de los roles de plataforma usados por `users.global_role_id`.

Respuesta:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "name": "superadmin"
}
```

- `GET /api/global-role` y `GET /api/global-role/{id}` listan u obtienen roles globales.
- `POST /api/global-role` recibe `{"name": "superadmin"}`; el nombre se normaliza con `trim`, no puede estar vacío, admite hasta 80 caracteres y es único (`409` si se repite).
- `PATCH /api/global-role/{id}` recibe `{"name": "..."}`. `DELETE /api/global-role/{id}` elimina la fila; Atlas-Tenant tolera `superadmin` y su alias `admin`.

## 8. Roles

Respuesta:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "name": "admin"
}
```

### Crear: `POST /api/role`

```json
{
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "name": "admin"
}
```

El nombre se normaliza con `trim`, admite hasta 80 caracteres y es único dentro de la organización `(organization_id, name)`; un duplicado devuelve `409`.

### Actualizar: `PATCH /api/role/{id}`

Solo acepta `name`. La organización no se puede cambiar.

### Eliminar: `DELETE /api/role/{id}`

Borra la fila.

## 9. Permisos

Misma estructura que roles:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "name": "project.read"
}
```

`POST /api/permission` requiere `organization_id` y `name`. El nombre se normaliza con `trim`, admite hasta 80 caracteres y es único dentro de la organización `(organization_id, name)`; un duplicado devuelve `409`. `PATCH /api/permission/{id}` solo acepta `name`. `DELETE` borra la fila.

## 9.1 Relaciones rol-permiso (`role_permission`)

CRUD de la tabla puente que Atlas-Tenant consulta para resolver los permisos de un rol. La clave es compuesta: `(role_id, permission_id)`.

Respuesta y cuerpo de creación:

```json
{
  "role_id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "permission_id": "3fa85f64-5717-4562-b3fc-2c963f66afa7"
}
```

- `GET /api/role-permission`: lista todas las relaciones.
- `GET /api/role-permission/{role_id}/{permission_id}`: obtiene una relación.
- `POST /api/role-permission`: crea una relación. Valida que el rol y el permiso existan y pertenezcan a la misma organización; si no, devuelve `400`. Una relación duplicada devuelve `409`.
- `PATCH /api/role-permission/{role_id}/{permission_id}`: recibe `role_id` y/o `permission_id` opcionales para cambiar la clave; vuelve a validar que ambos pertenezcan a la misma organización.
- `DELETE /api/role-permission/{role_id}/{permission_id}`: borra la relación.

## 10. Proyectos

Respuesta:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "name": "Apollo",
  "description": "Proyecto principal",
  "status": "active"
}
```

### Crear: `POST /api/project`

```json
{
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "name": "Apollo",
  "description": "Proyecto principal",
  "status": "active"
}
```

`description` es opcional. `status` vale `"active"` por defecto.

### Actualizar: `PATCH /api/project/{id}`

Acepta `name`, `description` y `status`. No se puede cambiar `organization_id`. Enviar `description: null` no borra la descripción: se interpreta como campo omitido. Para dejarla vacía hay que enviar `""`.

### Eliminar: `DELETE /api/project/{id}`

Borra la fila.

## 11. Tareas

Respuesta:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "project_id": "3fa85f64-5717-4562-b3fc-2c963f66afa9",
  "title": "Diseñar esquema",
  "description": "Definir tablas",
  "status": "pending"
}
```

### Crear: `POST /api/task`

```json
{
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "project_id": "3fa85f64-5717-4562-b3fc-2c963f66afa9",
  "title": "Diseñar esquema",
  "description": "Definir tablas",
  "status": "pending"
}
```

`description` es opcional. `status` vale `"pending"` por defecto. La organización y el proyecto referenciados deben existir.

### Actualizar: `PATCH /api/task/{id}`

Acepta `project_id`, `title`, `description` y `status`. No se puede cambiar `organization_id`.

### Eliminar: `DELETE /api/task/{id}`

Borra la fila.

## 12. Estado actual

El alcance de esta entrega está registrado en [ADR-005](decisions/ADR-005-administrative-crud.md).

- Core valida JWT HS256 emitidos por Atlas-Tenant (`Authorization: Bearer`) y restringe todo el CRUD administrativo a `superadmin`/`admin`; no se requiere autorización fina por permisos para esta API administrativa.
- RLS y transacciones por solicitud están activas con el rol `atlas_app`; `X-Atlas-Organization-Id` selecciona la organización activa y RLS verifica la membresía. No hay auditoría todavía.
- `users.status` se valida y normaliza a `Active`, `Pending` o `Inactive`; `status` sigue siendo texto libre en proyectos y tareas. En organizaciones es booleano.
- Una referencia foránea inexistente devuelve `400`. Una violación de unicidad devuelve `409` en todos los recursos, incluidos los correos duplicados de usuarios.
- El nombre de roles y permisos es único por organización y la membresía valida que el rol pertenezca a la organización. Las relaciones `role_permission` se administran por API y validan que rol y permiso pertenezcan a la misma organización. La API de membresías no expone `status`, a diferencia de lo descrito en [DATA-MODEL.md](DATA-MODEL.md).
