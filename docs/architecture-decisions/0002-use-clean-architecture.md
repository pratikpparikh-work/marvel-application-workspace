# ADR-0002: Use Clean/Hexagonal 3-Layer Architecture

## Status

Accepted

## Context

The Marvel Character Manager needs a maintainable, testable architecture that separates concerns and allows independent evolution of the domain model, application logic, and infrastructure.

## Decision

We will use a **3-layer Clean/hexagonal architecture** with the following layers:

1. **Shared Kernel (marvel-core)**: Errors, types, constants — no dependencies on other project crates
2. **Domain (marvel-domain)**: Entities, value objects, enums — pure Rust, no infrastructure dependencies
3. **Application (marvel-application)**: Services, DTOs, queries, traits — defines interfaces
4. **Infrastructure (marvel-infrastructure)**: PostgreSQL repos, cache, auth — implements application traits
5. **Presentation (marvel-api, marvel-app)**: HTTP API and frontend — depends on all layers

### Dependency Direction

```
core → domain → application → infrastructure → api/app
```

### Key Rules

- No upward dependencies: infrastructure never imports application
- Application defines traits; infrastructure implements them
- Domain has no infrastructure dependencies (no DB or HTTP crates)
- All cross-crate types are defined in core or domain

## Consequences

- **Pros**:
  - Clear separation of concerns
  - Easy to test (mock repositories for service tests)
  - Infrastructure can be swapped (e.g., Redis → Moka)
  - Domain logic is independent of frameworks
  - Changes to one layer don't cascade to inner layers

- **Cons**:
  - More boilerplate (DTOs, trait definitions)
  - Additional indirection (repository pattern)
  - Steeper learning curve for new developers

## Alternatives Considered

- **Monolithic architecture**: Simpler but harder to maintain as the project grows
- **Microservice architecture**: More flexible but adds operational complexity

## References

- [Clean Architecture by Robert C. Martin](https://www.pearson.com/us/higher-education/program/Martin-Clean-Architecture-Handbook-Craftsmanship-Series/PGM338426.html)
- [Hexagonal Architecture by Alistair Cockcroft](https://alistair.cockcroft.net/hexagonal-architecture/)
