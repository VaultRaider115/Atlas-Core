# Data Model — Atlas

## 1. Objetivo

Este documento define el modelo de datos de Atlas, incluyendo las entidades principales, sus relaciones, las restricciones de integridad y las reglas necesarias para garantizar el aislamiento entre organizaciones (*multi-tenancy*).

El modelo utiliza PostgreSQL como sistema de gestión de bases de datos, de acuerdo con la decisión registrada en [ADR-001](decisions/ADR-001-postgresql.md).

Este documento describe el modelo de datos de Atlas. Las entidades, sus relaciones y las políticas RLS compartidas con Atlas-Tenant están implementadas; el esquema de auditoría queda pendiente.

## 2. Principios de diseño

- **Integridad referencial:** las relaciones entre entidades deben estar protegidas mediante claves foráneas y restricciones de PostgreSQL.
- **Aislamiento multi-tenant:** cada organización debe acceder únicamente a sus propios recursos.
- **Defensa en profundidad:** el aislamiento se aplica mediante consultas con alcance organizacional y Row-Level Security (RLS).
- **Consistencia transaccional:** las operaciones que modifican varias entidades relacionadas deben ejecutarse dentro de transacciones cuando corresponda.
- **Preservación de datos:** suspender una organización no elimina sus datos ni modifica automáticamente el estado individual de sus usuarios o membresías.
- **Auditoría:** los cambios relevantes deben conservar información sobre quién realizó la operación, cuándo ocurrió y qué cambió.
- **Restricciones explícitas:** las invariantes importantes deben reforzarse en la base de datos, no depender exclusivamente de validaciones en la aplicación.

## 2.1 Flujo de datos de Atlas

El siguiente diagrama representa el flujo conceptual de una solicitud que consulta o modifica datos. Atlas-Tenant emite y valida la identidad (JWT) y resuelve el contexto tenant; la API administrativa de Atlas-Core delega las operaciones a PostgreSQL, donde se aplican las restricciones de integridad y las políticas RLS.

```mermaid
flowchart TD
    A["Cliente HTTP"] --> B["API Atlas"]
    B --> C["Autenticación JWT"]
    C --> D{"¿Identidad válida?"}

    D -- No --> E["401 Unauthorized"]
    D -- Sí --> F["Cargar membresía y organización"]

    F --> G{"¿Tiene acceso y la organización está activa?"}
    G -- No --> H["403 Forbidden"]
    G -- Sí --> I["Iniciar transacción PostgreSQL"]

    I --> J["Establecer contexto del tenant"]
    J --> K["Ejecutar operación de negocio"]
    K --> L["Aplicar restricciones de integridad y RLS"]

    L --> M{"¿Operación válida?"}
    M -- No --> N["ROLLBACK"]
    M -- Sí --> O["Registrar auditoría si corresponde"]

    O --> P["COMMIT"]
    P --> Q["Respuesta HTTP"]
    N --> R["Respuesta de error"]

    style E fill:#f8d7da,stroke:#b02a37,color:#212529
    style H fill:#f8d7da,stroke:#b02a37,color:#212529
    style N fill:#f8d7da,stroke:#b02a37,color:#212529
    style Q fill:#d1e7dd,stroke:#198754,color:#212529
```

### Consideraciones

- La autenticación identifica al usuario, pero no concede automáticamente acceso a una organización.
- La autorización debe comprobar la membresía, el rol y los permisos aplicables.
- El estado de la organización debe comprobarse de acuerdo con la política de suspensión de Atlas.
- El contexto del tenant debe establecerse dentro de la transacción para evitar contaminación entre conexiones reutilizadas del pool.
- PostgreSQL aplica las restricciones de integridad y las políticas RLS configuradas para las tablas correspondientes.
- Los cambios y sus registros de auditoría deben confirmarse juntos cuando la operación requiera atomicidad.
- Este diagrama describe el diseño previsto, no una implementación ya verificada.

## 2.2 Contratos compartidos con Atlas-Tenant

Atlas-Core y Atlas-Tenant comparten la misma base PostgreSQL y los siguientes contratos:

- **Autenticación:** el login, la emisión y la validación de JWT pertenecen a Atlas-Tenant. Atlas-Core no expone `/api/user/login` ni emite tokens.
- **Roles globales:** `global_roles` contiene al menos `superadmin` y `cliente`; `users.global_role_id` es `NOT NULL` y referencia `global_roles(id)`. Si un alta no informa `global_role_id`, Atlas-Core asigna `cliente`. Atlas-Core expone el CRUD de `global_roles` en `/api/global-role`; Atlas-Tenant reconoce `superadmin` y su alias `admin`.
- **Email:** `users.email_hmac` es el hex en minúsculas de `HMAC-SHA256(email)` y `users.email_ciphertext` es el hex en minúsculas de `nonce(12 bytes) || ciphertext || tag` con AES-256-GCM.
- **Contraseña:** `users.password_hash` es un PHC de Argon2id calculado sobre la contraseña normalizada en NFC. Atlas-Core valida UTF-8, normaliza a NFC y exige entre 15 y 128 caracteres Unicode contados sobre el string NFC.
- **Estados de usuario:** `users.status` solo usa `Active`, `Pending` e `Inactive`. En creación, un estado vacío se guarda como `Pending`.
- **Membresías:** un usuario puede pertenecer a varias organizaciones, con una membresía por `(user_id, organization_id)`. El `role_id` debe pertenecer a la misma `organization_id`.
- **Roles y permisos organizacionales:** `role` y `permission` pertenecen a una organización y su nombre es único por `(organization_id, name)`; el límite de nombre es 80 caracteres (y 120 para organizaciones), igual que en Atlas-Tenant. En `role_permission`, que Atlas-Core administra por `/api/role-permission`, rol y permiso deben pertenecer a la misma organización.

## 3. Entidades principales

### 3.1 Organization

Representa una organización dentro de Atlas y constituye la unidad principal de aislamiento de datos.

Responsabilidades:

- Identificar de forma única a cada organización.
- Mantener su estado operativo.
- Relacionarse con sus membresías, roles, proyectos y demás recursos.
- Permitir la suspensión y reactivación sin eliminar información.

Atributos conceptuales:

- `id`: identificador único.
- `name`: nombre de la organización.
- `status`: estado operativo.
- `created_at`: fecha de creación.
- `updated_at`: fecha de última modificación.

### 3.2 User

Representa la identidad global de una persona dentro de Atlas.

Responsabilidades:

- Mantener los datos de identidad y autenticación.
- Identificar al usuario independientemente de sus permisos dentro de una organización.
- Tener un rol global (`global_roles`) y cero o más membresías organizacionales (como máximo una por organización).

Atributos conceptuales:

- `id`: identificador único.
- `first_name`, `last_name`: nombres del usuario.
- `email_ciphertext`, `email_hmac`: correo cifrado con AES-256-GCM y su índice ciego HMAC-SHA256.
- `password_hash`: hash Argon2id de la contraseña normalizada en NFC.
- `status`: estado de la cuenta (`Active`, `Pending` o `Inactive`).
- `global_role_id`: referencia `NOT NULL` a `global_roles(id)`.
- `created_by`: referencia opcional al usuario que creó la cuenta.
- `created_at`: fecha de creación.
- `updated_at`: fecha de última modificación.

### 3.3 Membership

Representa la asociación de un usuario con una organización y determina el rol que tiene dentro de ella.

Responsabilidades:

- Vincular un usuario con una organización.
- Asignar un único rol al usuario dentro de esa organización.
- Mantener un estado independiente del estado de la cuenta y de la organización.

Atributos conceptuales:

- `id`: identificador único.
- `user_id`: referencia al usuario.
- `organization_id`: referencia a la organización.
- `role_id`: referencia al rol asignado.
- `status`: estado de la membresía.
- `created_at`: fecha de creación.
- `updated_at`: fecha de última modificación.

Un usuario puede pertenecer a varias organizaciones mediante una membresía por cada una. La combinación `(user_id, organization_id)` es única y cada membresía tiene un solo rol, que debe pertenecer a la misma organización.

### 3.4 Role

Representa un conjunto configurable de permisos dentro de una organización.

Responsabilidades:

- Definir un rol organizacional.
- Asociarse con una única organización.
- Agrupar los permisos que determinan las operaciones autorizadas.

Atributos conceptuales:

- `id`: identificador único.
- `organization_id`: organización propietaria del rol.
- `name`: nombre del rol.
- `created_at`: fecha de creación.
- `updated_at`: fecha de última modificación.

El nombre del rol es único dentro de su organización mediante la restricción `UNIQUE (organization_id, name)`.

### 3.5 Permission

Representa una capacidad reconocida por Atlas, como consultar proyectos o modificar tareas. Cada permiso pertenece a una única organización.

Responsabilidades:

- Definir un permiso organizacional.
- Asociarse con una única organización.

Atributos conceptuales:

- `id`: identificador único.
- `organization_id`: organización propietaria del permiso.
- `name`: nombre del permiso.
- `created_at`: fecha de creación.
- `updated_at`: fecha de última modificación.

Ejemplos conceptuales de nombre:

- `project.read`
- `project.create`
- `project.update`
- `task.read`
- `task.create`
- `task.update`

El nombre del permiso es único dentro de su organización mediante la restricción `UNIQUE (organization_id, name)`.

La autorización efectiva dependerá de los permisos asignados al rol de la membresía correspondiente.

### 3.6 RolePermission

Representa la relación entre roles y permisos.

Responsabilidades:

- Asociar un rol con múltiples permisos.
- Permitir que un mismo permiso se asigne a múltiples roles.
- Evitar asociaciones duplicadas.

Atributos conceptuales:

- `role_id`: referencia al rol.
- `permission_id`: referencia al permiso.

La combinación de ambos campos es la clave primaria (única). Además, `role_id` y `permission_id` deben pertenecer a la misma organización; Atlas-Core refuerza esta regla en el esquema compartido mediante el trigger documentado en [MIGRATIONS.md](MIGRATIONS.md).

### 3.7 Project

Representa un proyecto perteneciente a una organización.

Responsabilidades:

- Mantener la información del proyecto.
- Identificar a la organización propietaria.
- Relacionarse con sus tareas.
- Garantizar que sus recursos relacionados permanezcan dentro del mismo tenant.

Atributos conceptuales:

- `id`: identificador único.
- `organization_id`: organización propietaria.
- `name`: nombre del proyecto.
- `created_at`: fecha de creación.
- `updated_at`: fecha de última modificación.

### 3.8 Task

Representa una tarea asociada a un proyecto y a una organización.

Responsabilidades:

- Mantener la información de la tarea.
- Identificar directamente a la organización propietaria.
- Referenciar el proyecto al que pertenece.
- Impedir relaciones entre proyectos y tareas de organizaciones diferentes.

Atributos conceptuales:

- `id`: identificador único.
- `organization_id`: organización propietaria.
- `project_id`: proyecto al que pertenece.
- `title`: título de la tarea.
- `status`: estado de la tarea.
- `created_at`: fecha de creación.
- `updated_at`: fecha de última modificación.

La presencia de `organization_id` en `tasks` permite aplicar restricciones de integridad y políticas RLS directamente sobre la tabla.

### 3.9 GlobalRole

Representa el rol global de un usuario, independiente de sus roles dentro de cada organización.

Atributos conceptuales:

- `id`: identificador único.
- `name`: nombre único del rol global (`superadmin`, `cliente`, ...).
- `created_at`: fecha de creación.

Cada usuario referencia exactamente un rol global mediante `users.global_role_id`. El seed de los roles base `superadmin` y `cliente` está documentado en [MIGRATIONS.md](MIGRATIONS.md).

## 4. Diagrama entidad-relación

```mermaid
erDiagram
    GLOBAL_ROLES ||--o{ USERS : assigns
    ORGANIZATIONS ||--o{ MEMBERSHIPS : contains
    USERS ||--o{ MEMBERSHIPS : has
    ORGANIZATIONS ||--o{ ROLES : defines
    ROLES ||--o{ MEMBERSHIPS : assigned_to
    ROLES ||--o{ ROLE_PERMISSIONS : grants
    PERMISSIONS ||--o{ ROLE_PERMISSIONS : included_in
    ORGANIZATIONS ||--o{ PROJECTS : owns
    ORGANIZATIONS ||--o{ TASKS : owns
    PROJECTS ||--o{ TASKS : contains

    ORGANIZATIONS {
        uuid id PK
        string name
        string status
        timestamp created_at
        timestamp updated_at
    }

    GLOBAL_ROLES {
        uuid id PK
        string name
        timestamp created_at
    }

    USERS {
        uuid id PK
        string first_name
        string last_name
        string email_ciphertext
        string email_hmac
        string password_hash
        string status
        uuid global_role_id FK
        uuid created_by FK
        timestamp created_at
        timestamp updated_at
    }

    MEMBERSHIPS {
        uuid id PK
        uuid user_id FK
        uuid organization_id FK
        uuid role_id FK
        string status
        timestamp created_at
        timestamp updated_at
    }

    ROLES {
        uuid id PK
        uuid organization_id FK
        string name
        timestamp created_at
        timestamp updated_at
    }

    PERMISSIONS {
        uuid id PK
        uuid organization_id FK
        string name
    }

    ROLE_PERMISSIONS {
        uuid role_id PK, FK
        uuid permission_id PK, FK
    }

    PROJECTS {
        uuid id PK
        uuid organization_id FK
        string name
        timestamp created_at
        timestamp updated_at
    }

    TASKS {
        uuid id PK
        uuid organization_id FK
        uuid project_id FK
        string title
        string status
        timestamp created_at
        timestamp updated_at
    }
```
**Nota:** el diagrama representa la estructura conceptual propuesta. Los tipos definitivos, las restricciones compuestas y las cardinalidades deben validarse al elaborar el esquema SQL.

## 5. Relaciones y cardinalidades

| Relación | Cardinalidad | Regla |
|---|---|---|
| GlobalRole — User | 1:N | Cada usuario tiene exactamente un rol global. |
| Organization — Membership | 1:N | Una organización puede tener múltiples membresías. |
| User — Membership | 1:N | Un usuario puede tener una membresía por organización; `(user_id, organization_id)` es único. |
| Organization — Role | 1:N | Cada rol pertenece a una organización. |
| Organization — Permission | 1:N | Cada permiso pertenece a una organización. |
| Role — Membership | 1:N | Un rol puede asignarse a múltiples membresías. |
| Role — Permission | N:M | Se implementa mediante `role_permissions`. |
| Organization — Project | 1:N | Cada proyecto pertenece a una organización. |
| Organization — Task | 1:N | Cada tarea pertenece directamente a una organización. |
| Project — Task | 1:N | Cada tarea pertenece a un proyecto. |

## 6. Restricciones de integridad

### 6.1 Una membresía por usuario y organización

La tabla `membership` tiene la restricción `UNIQUE (user_id, organization_id)`. Un usuario puede pertenecer a varias organizaciones, pero no puede tener dos membresías en la misma organización.

### 6.2 El rol debe pertenecer a la misma organización

Una membresía no debe poder utilizar un rol perteneciente a otra organización.

Atlas-Core lo valida en `MembershipService` antes de crear o actualizar. Para garantizarlo también mediante PostgreSQL:

- `role` debe disponer de una clave única sobre `(organization_id, id)`.
- `membership` debe relacionar `(organization_id, role_id)` con `(organization_id, id)` de `role`.
- La clave foránea simple `membership_role_id_fkey` puede eliminarse al quedar cubierta por la compuesta.

El SQL exacto está en [MIGRATIONS.md](MIGRATIONS.md).

### 6.3 Una tarea y su proyecto deben pertenecer al mismo tenant

La tabla `tasks` debe incluir `organization_id` y `project_id`.

Para garantizar que la tarea y su proyecto pertenezcan a la misma organización:

- `projects` debe disponer de una clave única sobre `(organization_id, id)`.
- `tasks` debe tener una clave foránea compuesta `(organization_id, project_id)` que referencie `(organization_id, id)` en `projects`.

Dos claves foráneas independientes hacia `organizations` y `projects` no garantizan por sí solas que ambos recursos pertenezcan a la misma organización.

### 6.4 Evitar permisos duplicados y mezcla de organizaciones

La combinación `(role_id, permission_id)` de `role_permission` es la clave primaria, por lo que no admite duplicados. Atlas-Core expone su CRUD y valida en `RolePermissionService` que ambos identificadores pertenezcan a la misma organización; como `role_permission` no almacena `organization_id`, se recomienda además el trigger de validación documentado en [MIGRATIONS.md](MIGRATIONS.md).

### 6.5 Unicidad de roles y permisos

El nombre de un rol y el de un permiso son únicos dentro de su organización:

- `role`: `UNIQUE (organization_id, name)`.
- `permission`: `UNIQUE (organization_id, name)`.

Los servicios aplican `trim` al nombre y las violaciones de unicidad se traducen en `409 Conflict`.

## 7. Aislamiento multi-tenant

Atlas combinará dos mecanismos de aislamiento:

1. **Capa de aplicación:** las consultas y operaciones protegidas deben incluir el alcance de la organización autorizada.
2. **PostgreSQL Row-Level Security (RLS):** las políticas de la base de datos proporcionarán una segunda barrera frente a accesos a filas de otros tenants.

Las tablas que contengan recursos organizacionales, como `projects` y `tasks`, deberán contar con políticas RLS apropiadas. Las tablas adicionales que contengan información de una organización también deberán evaluarse individualmente.

El contexto de la organización utilizado por RLS debe establecerse de forma local a la transacción para evitar que una conexión reutilizada del pool conserve el contexto de una solicitud anterior.

Las políticas RLS no sustituyen la autenticación ni la autorización. La aplicación debe impedir que un usuario seleccione arbitrariamente un `organization_id` y obtenga acceso a una organización de la que no forma parte.

También deberán evaluarse los permisos del rol de conexión de PostgreSQL, el uso de `FORCE ROW LEVEL SECURITY` cuando corresponda y las excepciones administrativas.

Véase [ADR-002 — Multi-tenant Isolation](decisions/ADR-002-multi-tenant-isolation.md).

## 8. Suspensión de organizaciones

El estado de una organización controla si se permiten operaciones protegidas dentro de ella.

La política funcional acordada establece que:

- Una organización suspendida no puede realizar operaciones protegidas, incluidas las lecturas.
- La suspensión no elimina sus datos ni sus relaciones.
- La suspensión no cambia automáticamente el estado individual de los usuarios o las membresías.
- La reactivación de la organización no reactiva automáticamente cuentas o membresías suspendidas por separado.
- Los cambios de estado deben auditarse.

El mecanismo de concurrencia que garantiza el cumplimiento de esta política, incluso para operaciones que ya estén en curso, debe validarse por separado. La política funcional está aceptada; el protocolo técnico aún requiere validación.

Véase [ADR-004 — Organization Suspension](decisions/ADR-004-organization-suspension.md).

## 9. Índices iniciales

Los índices deben responder a las consultas reales y validarse mediante mediciones.

Índices candidatos:

- `users(global_role_id)`: unión con `global_roles` y validación de la FK.
- `membership(user_id, organization_id)`: ya cubierto por la restricción `UNIQUE`.
- `membership(organization_id)`: listado de membresías de una organización.
- `membership(organization_id, role_id)`: soporte de la FK compuesta hacia `role`.
- `role(organization_id, name)` y `permission(organization_id, name)`: ya cubiertos por sus restricciones `UNIQUE`.
- `role_permission(permission_id)`: búsqueda de roles que incluyen un permiso.
- `project(organization_id)`: listado de proyectos por organización.
- `task(organization_id, project_id)`: consulta de tareas por organización y proyecto.

Las claves primarias y restricciones `UNIQUE` normalmente crean sus propios índices en PostgreSQL. No se deben duplicar índices sin una razón demostrable.

La existencia de una clave foránea no crea automáticamente un índice en las columnas de la tabla que la referencia. Por ello, los índices de las tablas dependientes deben evaluarse según las operaciones de consulta, eliminación y actualización.

La validación debe incluir `EXPLAIN (ANALYZE, BUFFERS)` con datos y consultas representativos.

## 10. Auditoría

Atlas deberá registrar las operaciones relevantes que cambien el estado del sistema, especialmente:

- Suspensión y reactivación de organizaciones.
- Cambios de roles y permisos.
- Suspensión y reactivación de cuentas o membresías.
- Cambios relevantes en proyectos y tareas.
- Otras operaciones sensibles definidas por los requisitos funcionales.

El registro de auditoría debería incluir, según el tipo de evento:

- Identificador del evento.
- Actor que realizó la operación.
- Organización afectada, cuando corresponda.
- Tipo de operación.
- Entidad afectada y su identificador.
- Fecha y hora.
- Valores anteriores y posteriores cuando sean necesarios.

Cuando una modificación y su evento de auditoría deban ser atómicos, ambos deben registrarse en la misma transacción de PostgreSQL.

Los detalles definitivos del esquema de auditoría quedan pendientes de diseño.

## 11. Referencias

- [ADR-001 — PostgreSQL](decisions/ADR-001-postgresql.md)
- [ADR-002 — Multi-tenant Isolation](decisions/ADR-002-multi-tenant-isolation.md)
- [ADR-003 — Role per Membership](decisions/ADR-003-role-per-membership.md)
- [ADR-004 — Organization Suspension](decisions/ADR-004-organization-suspension.md)
- [ADR-005 — CRUD administrativo](decisions/ADR-005-administrative-crud.md)

## 12. Estado del modelo

El modelo compartido con Atlas-Tenant ya define:

- Roles globales en `global_roles` referenciados por `users.global_role_id`, con seed base `superadmin` y `cliente`.
- Roles y permisos por organización con unicidad `(organization_id, name)`.
- Una membresía por `(user_id, organization_id)` y validación de que el rol pertenezca a la organización.
- Estados de usuario `Active`, `Pending` e `Inactive`.
- Formatos de `email_hmac`, `email_ciphertext`, `password_hash` (Argon2id sobre NFC) y política de contraseña 15–128 caracteres Unicode.

Quedan pendientes o requieren validación adicional:

- El catálogo de permisos personalizados por organización frente a un catálogo global.
- Los estados válidos de membresías y organizaciones.
- La política de normalización de correos electrónicos.
- El esquema de auditoría y las migraciones versionadas en este repositorio.
- Las políticas RLS, el rol `atlas_app` y los refuerzos de integridad ya están aplicados en la base compartida; los archivos SQL de migración se mantienen en el repositorio de Atlas-Tenant.
