# ADR-005: CRUD administrativo como primera entrega

- **Estado:** Aceptado
- **Fecha:** 2026-12-12

## Contexto

Atlas necesita validar el modelo de datos, las consultas SQL y los contratos HTTP antes de implementar autenticación, autorización y Row-Level Security (RLS).

Las reglas de autorización dependen de entidades como usuarios, organizaciones, membresías, roles y permisos. Si se implementaban antes del CRUD, no había datos ni operaciones sobre las que comprobarlas. Tampoco se podía verificar el esquema ni detectar errores de persistencia.

## Decisión

La primera entrega expone un CRUD administrativo de usuarios, organizaciones, membresías, roles, permisos, proyectos y tareas.

Las rutas son públicas y no filtran por organización. No son los flujos de uso final de la aplicación y no deben considerarse listas para producción.

La implementación mantiene una separación por capas:

- `model`: modelo de persistencia y DTO.
- `repo`: consultas y persistencia con SQLx.
- `service`: validaciones y casos de uso.
- `handler`: extracción de la solicitud y respuesta HTTP.
- `routes`: rutas de Axum.

Todas las entidades usan los mismos contratos definidos por `Repository<T>` y `ServiceG`.

Autenticación, autorización por rol, RLS, auditoría, transacciones de aplicación y migraciones versionadas quedan fuera de esta entrega.

## Alternativas consideradas

### 1. Implementar autenticación y RLS antes del CRUD

Se descartó porque habría retrasado la validación del esquema y de las consultas, y porque las comprobaciones de autorización necesitan entidades y datos que todavía no existían.

### 2. Usar acceso directo a PostgreSQL para tareas administrativas

Se descartó porque no ejercita la API ni sus contratos HTTP, y concentra la lógica de persistencia fuera de las capas previstas.

### 3. CRUD con autenticación parcial

Se descartó porque agrega sesiones, tokens y comprobaciones de permisos antes de estabilizar el modelo de datos.

## Consecuencias

- Permite validar el esquema, las consultas y las respuestas HTTP con datos reales.
- Cualquier cliente puede leer, crear, modificar y eliminar registros.
- Las rutas no aplican aislamiento por organización.
- La API no debe exponerse en redes no confiables ni desplegarse como versión de producción.
- La deuda de seguridad debe cerrarse antes de una versión para usuarios finales: autenticación, autorización por permisos, RLS, transacciones, auditoría, migraciones y pruebas de integración.
- Los servicios y repositorios actuales sirven de base para agregar esas comprobaciones sin reescribir el CRUD.

## Estado de la entrega

La entrega está terminada. El repositorio, la arquitectura y el diseño de software están completos.

## Referencias

- [ADR-001: Usar PostgreSQL como base de datos](ADR-001-postgresql.md)
- [ADR-002: Aislamiento multi-tenant de datos](ADR-002-multi-tenant-isolation.md)
- [ADR-003: Un rol por membresía](ADR-003-role-per-membership.md)
- [ADR-004: Suspensión de organizaciones](ADR-004-organization-suspension.md)
- [API administrativa](../API.md)
- [Arquitectura](../ARCHITECTURE.md)
