# Migraciones y SQL de integridad

Atlas-Core y Atlas-Tenant comparten el esquema PostgreSQL. El repositorio no versiona migraciones todavía (`*.sql` está excluido de Git), por lo que este documento concentra el SQL necesario para alinear la base compartida con el código.

El esquema actual ya dispone de las claves únicas `membership(user_id, organization_id)`, `role(organization_id, name)`, `permission(organization_id, name)`, la clave primaria `role_permission(role_id, permission_id)` y los índices de las claves foráneas más relevantes. Las secciones siguientes recogen el seed de roles globales y los refuerzos recomendados.

## 1. Roles globales base

Atlas-Tenant y Atlas-Core esperan los roles globales `superadmin` y `cliente`. El alta de usuarios sin `global_role_id` usa `cliente` por defecto.

```sql
INSERT INTO global_roles (name)
VALUES ('superadmin'), ('cliente')
ON CONFLICT (name) DO NOTHING;
```

Verificación:

```sql
SELECT id, name
FROM global_roles
WHERE name IN ('superadmin', 'cliente')
ORDER BY name;
```

Los roles globales heredados que ya existan en la base no se eliminan.

## 2. Integridad de membresías y rol por organización

Una membresía debe usar un rol de su misma organización. Además de la validación en `MembershipService`, se recomienda reforzarlo en PostgreSQL con una clave foránea compuesta:

```sql
-- Clave candidata que permite la FK compuesta
ALTER TABLE role
    ADD CONSTRAINT role_organization_id_id_key UNIQUE (organization_id, id);

-- El rol referenciado debe pertenecer a la misma organización
ALTER TABLE membership
    ADD CONSTRAINT membership_organization_role_fkey
    FOREIGN KEY (organization_id, role_id)
    REFERENCES role (organization_id, id);

-- La FK simple anterior queda cubierta por la compuesta y puede eliminarse
ALTER TABLE membership
    DROP CONSTRAINT IF EXISTS membership_role_id_fkey;
```

La validación en la aplicación devuelve `400 Bad Request` antes de escribir cuando el rol no existe o pertenece a otra organización.

## 3. Unicidad de roles y permisos por organización

El nombre de un rol y el de un permiso deben ser únicos dentro de su organización:

```sql
ALTER TABLE role
    ADD CONSTRAINT role_organization_id_name_key UNIQUE (organization_id, name);

ALTER TABLE permission
    ADD CONSTRAINT permission_organization_id_name_key UNIQUE (organization_id, name);
```

En el esquema compartido actual estas restricciones ya existen. Las violaciones se traducen en `409 Conflict`.

## 4. Integridad de `role_permission` por organización

`role_permission` no tiene columna `organization_id`. Atlas-Core expone su CRUD en `/api/role-permission` y valida en el servicio que el rol y el permiso pertenezcan a la misma organización. Para impedir que otro escritor o SQL directo asocie un rol con un permiso de otra organización sin cambiar las columnas compartidas, se recomienda este trigger:

```sql
CREATE OR REPLACE FUNCTION enforce_role_permission_same_organization()
RETURNS trigger
LANGUAGE plpgsql
AS $$
DECLARE
    role_organization_id uuid;
    permission_organization_id uuid;
BEGIN
    SELECT organization_id
      INTO role_organization_id
      FROM role
     WHERE id = NEW.role_id;

    SELECT organization_id
      INTO permission_organization_id
      FROM permission
     WHERE id = NEW.permission_id;

    IF role_organization_id IS NULL
        OR permission_organization_id IS NULL
        OR role_organization_id <> permission_organization_id
    THEN
        RAISE EXCEPTION 'El rol y el permiso deben pertenecer a la misma organización'
            USING ERRCODE = '23514';
    END IF;

    RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS role_permission_same_organization ON role_permission;

CREATE TRIGGER role_permission_same_organization
BEFORE INSERT OR UPDATE OF role_id, permission_id ON role_permission
FOR EACH ROW EXECUTE FUNCTION enforce_role_permission_same_organization();
```

La clave primaria `(role_id, permission_id)` ya evita asociaciones duplicadas. Atlas-Core traduce las violaciones de `CHECK`/trigger (`23514`) y de clave foránea (`23503`) a `400 Bad Request`.

## 5. Índices recomendados

Los índices siguientes complementan los ya creados por las restricciones únicas y las claves foráneas:

```sql
CREATE INDEX IF NOT EXISTS users_global_role_id_idx
    ON users (global_role_id);

CREATE INDEX IF NOT EXISTS membership_organization_id_role_id_idx
    ON membership (organization_id, role_id);

-- Ya presentes en el esquema compartido:
-- membership_organization_id_idx
-- role_permission_permission_id_idx
-- project_organization_id_idx
-- task_organization_id_idx
-- task_project_id_idx
```

`users(email_hmac)` ya está cubierto por la restricción única que usa Atlas-Tenant para buscar usuarios por correo.

## 6. Formatos compartidos y estados

- `users.email_hmac`: hexadecimal en minúsculas de `HMAC-SHA256(email)`.
- `users.email_ciphertext`: hexadecimal en minúsculas de `nonce(12 bytes) || ciphertext || tag` de AES-256-GCM.
- `users.password_hash`: PHC de Argon2id calculado sobre la contraseña normalizada a NFC.
- `users.status`: `Active`, `Pending` o `Inactive`.
- `users.global_role_id`: `NOT NULL`, FK a `global_roles(id)`.

La contraseña debe ser UTF-8 válido, tener entre 15 y 128 caracteres Unicode contados sobre la forma NFC y se hashea con los parámetros actuales de Argon2id (que Atlas-Tenant lee desde el PHC).
