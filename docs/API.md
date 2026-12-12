# API administrativa de Atlas

Atlas expone un CRUD administrativo para gestionar usuarios, organizaciones, membresías, roles, permisos, proyectos y tareas. Son operaciones de administración sobre los registros; no forman parte de los flujos de uso final de la aplicación. Todas las rutas son públicas: todavía no se emiten ni validan tokens.

## Problema que resuelve

Atlas guarda datos de varias organizaciones en una misma base. Esta API permite crear, consultar, modificar y eliminar las entidades relacionadas sin acceso directo a PostgreSQL. El diseño incluye autenticación, autorización por rol y aislamiento por organización. Nada de eso está implementado: hoy no se valida la identidad ni se filtran las filas por organización, así que cualquier cliente puede operar sobre cualquier registro.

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
| `400 Bad Request` | Datos inválidos, campos vacíos, PATCH sin campos, referencia inexistente, JSON mal formado o UUID inválido en la ruta. |
| `404 Not Found` | El recurso no existe. |
| `409 Conflict` | Violación de unicidad, por ejemplo un nombre de organización repetido. |
| `415 Unsupported Media Type` | Falta `Content-Type: application/json`. |
| `422 Unprocessable Entity` | JSON válido con campos faltantes o de tipo incorrecto. |
| `500 Internal Server Error` | Error de base de datos o de criptografía. |

Los errores de la aplicación devuelven solo el código. Los rechazos de extracción de Axum (`400`, `415`, `422`) pueden incluir un texto explicativo en el cuerpo.

Los listados no tienen filtros ni paginación: devuelven todas las filas.

## 2. Endpoints

| Recurso | Ruta base | Crear | Actualizar | Eliminar |
|---|---|---|---|---|
| Usuarios | `/api/user` | `POST /` | `PATCH /{id}` | `DELETE /{id}` (baja lógica) |
| Organizaciones | `/api/organization` | `POST /` | `PATCH /{id}` | `DELETE /{id}` (suspensión) |
| Membresías | `/api/membership` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
| Roles | `/api/role` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
| Permisos | `/api/permission` | `POST /` | `PATCH /{id}` | `DELETE /{id}` |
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
  "last_name": "Lovelace"
}
```

El listado y el detalle no devuelven `status`.

### Crear: `POST /api/user`

```json
{
  "email": "user@example.com",
  "password": "secret",
  "first_name": "Ada",
  "last_name": "Lovelace",
  "status": "Active"
}
```

Todas las claves son obligatorias. Si `status` llega vacío, se guarda como `Pending`. El email se cifra con AES-256-GCM y se indexa con HMAC-SHA256. La contraseña se guarda con Argon2id. Un email duplicado devuelve `500`, no `409`.

### Actualizar: `PATCH /api/user/{id}`

Usa el mismo cuerpo que la creación y también exige todas las claves. Los campos con string vacío no se modifican.

### Eliminar: `DELETE /api/user/{id}`

Marca `status = 'Inactive'`; no borra la fila.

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

Las tres claves son obligatorias.

### Actualizar: `PATCH /api/membership/{id}`

Acepta `user_id`, `organization_id` y `role_id`, todos opcionales. Hay que enviar al menos uno.

### Eliminar: `DELETE /api/membership/{id}`

Borra la fila.

## 7. Roles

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

### Actualizar: `PATCH /api/role/{id}`

Solo acepta `name`. La organización no se puede cambiar.

### Eliminar: `DELETE /api/role/{id}`

Borra la fila.

## 8. Permisos

Misma estructura que roles:

```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "organization_id": "3fa85f64-5717-4562-b3fc-2c963f66afa8",
  "name": "project.read"
}
```

`POST /api/permission` requiere `organization_id` y `name`. `PATCH /api/permission/{id}` solo acepta `name`. `DELETE` borra la fila.

## 9. Proyectos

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

## 10. Tareas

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

## 11. Estado actual

El alcance de esta entrega está registrado en [ADR-005](decisions/ADR-005-administrative-crud.md).

- No hay autenticación ni autorización. Cualquier cliente puede llamar a todos los endpoints.
- No hay RLS, transacciones de aplicación ni auditoría.
- `status` es texto libre en usuarios, proyectos y tareas; en organizaciones es booleano.
- Una referencia foránea inexistente devuelve `400`. Una violación de unicidad devuelve `409` en organizaciones, membresías, roles, permisos, proyectos y tareas, pero `500` en usuarios.
- La API de membresías no expone `status`, a diferencia de lo descrito en [DATA-MODEL.md](DATA-MODEL.md).
