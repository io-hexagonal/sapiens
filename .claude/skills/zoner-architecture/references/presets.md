# Presets

The stable presets Zoner can enforce, in catalog order. For each: when it fits, its
roles (in precedence order: the first role whose selectors match a file gets it;
`*` marks a required role), and the folders a new module starts with, per language.
`zoner_capture {"action": "catalog"}` returns the same data (without the partition
presets, which are never one module's preset). A preset is listed only for the languages
Zoner proposes it for.

## hexagonal@1 (ports-and-adapters)

**Fits when:** A service or tool whose core logic must stay independent of frameworks, databases and delivery mechanisms, with several adapters (HTTP, CLI, queues, storage) plugged into one domain through ports.

**Roles:** `bootstrap`, `port.in`, `port.out`*, `adapter.in`, `adapter.out`*, `application`*, `domain`*, `shared`

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/domain` | `domain` | Entities, value objects and domain rules; no framework, IO or adapter imports. |
| `src/application` | `application` | Use cases that orchestrate the domain and talk to the outside only through ports. |
| `src/ports/in` | `port.in` | Driving ports: the interfaces the use cases offer to inbound adapters. |
| `src/ports/out` | `port.out` | Driven ports: interfaces for storage, messaging and external services, implemented by outbound adapters. |
| `src/adapters/in/http` | `adapter.in` | One folder per inbound adapter (http, cli); it calls driving ports and never another adapter. |
| `src/adapters/out/db` | `adapter.out` | One folder per outbound adapter (db, queue); it implements a driven port. |
| `src/bootstrap` | `bootstrap` | The composition root: wires adapters to ports and starts the program (`src/main.ts` also counts). |

### Layout: Python

| Folder | Role | What goes there |
|---|---|---|
| `app/domain` | `domain` | Entities, value objects and domain rules; `app` is your import package. |
| `app/application` | `application` | Use cases that orchestrate the domain and talk to the outside only through ports. |
| `app/ports/inbound` | `port.in` | Driving ports: Protocols or ABCs the use cases offer to inbound adapters (`in` is a Python keyword, so the package is `inbound`). |
| `app/ports/outbound` | `port.out` | Driven ports: Protocols or ABCs for storage and external services. |
| `app/adapters/inbound/http` | `adapter.in` | One package per inbound adapter (http, cli); it calls driving ports. |
| `app/adapters/outbound/db` | `adapter.out` | One package per outbound adapter (db, queue); it implements a driven port. |
| `app/bootstrap` | `bootstrap` | The composition root: wires adapters to ports (`app/__main__.py` also counts). |

### Layout: Rust

| Folder | Role | What goes there |
|---|---|---|
| `src/domain` | `domain` | Entities, value objects and domain rules; no IO, async runtime or adapter imports. |
| `src/application` | `application` | Use cases that orchestrate the domain through port traits. |
| `src/ports/inbound` | `port.in` | Driving port traits the use cases implement (`in` is a Rust keyword, so the folder is `inbound`). |
| `src/ports/outbound` | `port.out` | Driven port traits for storage and external services, implemented by outbound adapters. |
| `src/adapters/inbound/cli` | `adapter.in` | One module per inbound adapter (cli, http); it calls driving ports. |
| `src/adapters/outbound/db` | `adapter.out` | One module per outbound adapter (db, queue); it implements a driven port trait. |
| `src/bin` | `bootstrap` | Binary entry points that wire adapters to ports (`src/main.rs` also counts). |

### Layout: Go

| Folder | Role | What goes there |
|---|---|---|
| `internal/domain` | `domain` | Entities, value objects and domain rules; standard library only. |
| `internal/app` | `application` | Use cases that orchestrate the domain through port interfaces. |
| `internal/ports/in` | `port.in` | Driving ports: the interfaces the use cases offer to inbound adapters. |
| `internal/ports/out` | `port.out` | Driven ports: interfaces for storage and external services, implemented by outbound adapters. |
| `internal/adapters/in/http` | `adapter.in` | One package per inbound adapter (http, scheduler) under internal/adapters/in; its handlers call the inbound port interfaces (internal/ports/in), never the use cases directly. |
| `internal/adapters/out/postgres` | `adapter.out` | One package per outbound adapter (postgres, queue) under internal/adapters/out; it implements a port interface. Any other internal/adapters/<x> is outbound. |
| `cmd/server` (files like `main`) | `bootstrap` | The main package: wires adapters to ports and starts the server. |

## clean@1 (ports-and-adapters)

**Fits when:** An application with rich business rules that should outlive its UI, database and frameworks, where use cases (interactors) are the unit of design and the team accepts explicit boundaries.

**Roles:** `bootstrap`, `usecases.boundary`, `interface_adapters`*, `frameworks`, `usecases`*, `entities`*

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/entities` | `entities` | Enterprise entities and business rules; they import nothing outside this folder. |
| `src/usecases` | `usecases` | Interactors, one per use case; they depend on entities and boundaries only. |
| `src/usecases/boundaries` (files like `PlaceOrderInputBoundary`) | `usecases.boundary` | Input and output boundaries and gateways, named `*InputBoundary`, `*OutputBoundary` or `*Gateway`. |
| `src/adapters/web` | `interface_adapters` | Controllers, presenters and gateway implementations, one folder per adapter. |
| `src/frameworks` | `frameworks` | Framework and driver glue: web server, ORM, configuration. |
| `src/bootstrap` | `bootstrap` | The composition root that wires frameworks, adapters and interactors (`src/main.ts` also counts). |

### Layout: Python

| Folder | Role | What goes there |
|---|---|---|
| `app/entities` | `entities` | Enterprise entities and business rules; `app` is your import package. |
| `app/use_cases` | `usecases` | Interactors, one per use case; they depend on entities and boundaries only. |
| `app/use_cases/boundaries` (files like `place_order_input_boundary`) | `usecases.boundary` | Boundaries and gateways, named `*_input_boundary.py`, `*_output_boundary.py` or `*_gateway.py`. |
| `app/adapters/web` | `interface_adapters` | Controllers, presenters and gateway implementations, one package per adapter. |
| `app/frameworks` | `frameworks` | Framework and driver glue: web framework, ORM, configuration. |
| `app/bootstrap` | `bootstrap` | The composition root (`app/__main__.py` also counts). |

### Layout: Rust

| Folder | Role | What goes there |
|---|---|---|
| `src/entities` | `entities` | Enterprise entities and business rules; no IO or framework crates. |
| `src/usecases` | `usecases` | Interactors, one module per use case. |
| `src/usecases/boundaries` (files like `place_order_input_boundary`) | `usecases.boundary` | Boundary and gateway traits, in files named `*_input_boundary.rs`, `*_output_boundary.rs` or `*_gateway.rs`. |
| `src/adapters/web` | `interface_adapters` | Controllers, presenters and gateway implementations, one module per adapter. |
| `src/frameworks` | `frameworks` | Framework and driver glue: web server, database driver, configuration. |
| `src/bin` | `bootstrap` | Binary entry points that wire everything together (`src/main.rs` also counts). |

### Layout: Go

| Folder | Role | What goes there |
|---|---|---|
| `internal/entity` | `entities` | Enterprise entities and business rules; standard library only. |
| `internal/usecase` | `usecases` | Interactors, one file or package per use case. |
| `internal/usecase/port` | `usecases.boundary` | Boundary and gateway interfaces the interactors use. |
| `internal/handler` | `interface_adapters` | Controllers and presenters: HTTP or gRPC handlers that call interactors. |
| `internal/repository` | `interface_adapters` | Gateway implementations: repositories behind the boundary interfaces. |
| `internal/drivers` | `frameworks` | Framework and driver glue: database connections, server setup. |
| `cmd/server` (files like `main`) | `bootstrap` | The main package that wires everything together. |

## onion@1 (ports-and-adapters)

**Fits when:** A domain-centric application (often DDD) where the domain model sits at the center, domain and application services form rings around it, and infrastructure and UI stay on the outside.

**Roles:** `core.interface`, `infrastructure`*, `ui`, `application_services`*, `domain_services`, `domain_model`*

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/domain/model` | `domain_model` | Entities, aggregates and value objects: the center ring. |
| `src/domain/services` | `domain_services` | Domain services: logic spanning several aggregates. |
| `src/domain/interfaces` | `core.interface` | Repository and service interfaces the outer rings implement. |
| `src/application` | `application_services` | Application services: use cases that coordinate the domain. |
| `src/infrastructure/db` | `infrastructure` | One folder per infrastructure adapter; it implements the core interfaces. |
| `src/api/rest` | `ui` | One folder per delivery mechanism (rest, web) that calls application services. |

### Layout: Python

| Folder | Role | What goes there |
|---|---|---|
| `app/domain/model` | `domain_model` | Entities, aggregates and value objects; `app` is your import package. |
| `app/domain/services` | `domain_services` | Domain services: logic spanning several aggregates. |
| `app/domain/interfaces` | `core.interface` | Repository and service Protocols or ABCs the outer rings implement. |
| `app/application` | `application_services` | Application services: use cases that coordinate the domain. |
| `app/infrastructure/db` | `infrastructure` | One package per infrastructure adapter; it implements the core interfaces. |
| `app/api/rest` | `ui` | One package per delivery mechanism (rest, web) that calls application services. |

### Layout: Rust

| Folder | Role | What goes there |
|---|---|---|
| `src/domain/model` | `domain_model` | Entities, aggregates and value objects: the center ring. |
| `src/domain/services` | `domain_services` | Domain services: logic spanning several aggregates. |
| `src/domain/interfaces` | `core.interface` | Repository and service traits the outer rings implement. |
| `src/application` | `application_services` | Application services: use cases that coordinate the domain. |
| `src/db_infra` | `infrastructure` | Infrastructure adapters; the `_infra` suffix is what maps the module. |
| `src/http_web` | `ui` | Delivery (HTTP); the `_web` or `_cli` suffix is what maps the module. |

### Layout: Go

| Folder | Role | What goes there |
|---|---|---|
| `internal/domain/model` | `domain_model` | Entities, aggregates and value objects; standard library only. |
| `internal/domain/service` | `domain_services` | Domain services: logic spanning several aggregates. |
| `internal/domain/ports` | `core.interface` | Repository and service interfaces the outer rings implement. |
| `internal/app` | `application_services` | Application services: use cases that coordinate the domain. |
| `internal/infrastructure/postgres` | `infrastructure` | One package per infrastructure adapter; it implements the core interfaces. |
| `internal/handler` | `ui` | HTTP or gRPC handlers that call application services. |

## layered@1 (ordered-layers)

**Fits when:** A CRUD-style service or a team new to explicit architecture: presentation calls business logic, which calls persistence, with the fewest concepts to learn and the cheapest migration from unstructured code.

**Roles:** `presentation`*, `business`*, `persistence`*, `shared`

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/controllers` | `presentation` | Routes, controllers and request/response mapping; they call services only. |
| `src/services` | `business` | Business logic; it calls repositories, never controllers. |
| `src/repositories` | `persistence` | Data access: queries, ORM models and external storage clients. |
| `src/shared` | `shared` | Small cross-cutting helpers every layer may import. |

### Layout: Python

| Folder | Role | What goes there |
|---|---|---|
| `app/api` | `presentation` | Routes and views; they call services only. `app` is your import package. |
| `app/services` | `business` | Business logic; it calls repositories, never the API layer. |
| `app/repositories` | `persistence` | Data access: queries, ORM models and storage clients. |
| `app/common` | `shared` | Small cross-cutting helpers every layer may import. |

### Layout: Rust

| Folder | Role | What goes there |
|---|---|---|
| `src/api` | `presentation` | Handlers and request/response mapping; they call services only. |
| `src/services` | `business` | Business logic; it calls the db layer, never the api layer. |
| `src/db` | `persistence` | Data access: queries and storage clients. |
| `src/shared` | `shared` | Small cross-cutting helpers every layer may use. |

### Layout: Go

| Folder | Role | What goes there |
|---|---|---|
| `internal/handler` | `presentation` | HTTP or gRPC handlers; they call services only. |
| `internal/service` | `business` | Business logic; it calls repositories, never handlers. |
| `internal/repository` | `persistence` | Data access: queries and storage clients. |
| `internal/shared` | `shared` | Small cross-cutting helpers every layer may import. |

## mvc@1 (ui-role-patterns)

**Fits when:** A server-rendered web application built on an MVC framework (Express, Django, Rails-style), where controllers handle requests, models hold data and views render pages.

**Roles:** `model`*, `view`*, `controller`*, `service`

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/models` | `model` | Data models and their persistence; no view or controller imports. |
| `src/views` | `view` | Templates and view helpers; they read models, never controllers. |
| `src/controllers` | `controller` | Request handlers that load models and render views. |
| `src/services` | `service` | Business logic shared by controllers. |

### Layout: Python

| Folder | Role | What goes there |
|---|---|---|
| `app/models` | `model` | Data models (or `app/models.py`); `app` is your import package. |
| `app/templates` | `view` | Templates rendered by the views. |
| `app/views` | `controller` | Django-style views (or `app/views.py`): the request handlers. |
| `app/services` | `service` | Business logic shared by the request handlers. |

### Layout: Rust

| Folder | Role | What goes there |
|---|---|---|
| `src/models` | `model` | Data models and their persistence. |
| `src/views` | `view` | Templates and rendering code. |
| `src/controllers` | `controller` | Request handlers that load models and render views. |
| `src/services` | `service` | Business logic shared by controllers. |

## mvp@1 (ui-role-patterns)

**Fits when:** A UI application whose views must stay passive and testable: a presenter per screen holds the logic and talks to the view only through a contract interface.

**Roles:** `view_contract`*, `presenter`*, `view`*, `model`

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/contracts` (files like `LoginContract`) | `view_contract` | One `<Screen>Contract` (or `I<Screen>View`) interface per screen. |
| `src/presenters` (files like `LoginPresenter`) | `presenter` | One `<Screen>Presenter` per screen; it sees the view only through its contract. |
| `src/views` | `view` | Passive views that implement a contract and forward events to their presenter. |
| `src/models` | `model` | Data, repositories and API clients the presenters use. |

## mvvm@1 (ui-role-patterns)

**Fits when:** A data-bound UI application (React, Vue, Angular, React Native) where view models expose state and commands, views bind to them, and data access stays below a domain layer.

**Roles:** `viewmodel`*, `view`*, `domain`, `data`*

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/viewmodels` (files like `LoginViewModel`) | `viewmodel` | One `<Screen>ViewModel` per screen: state and commands, no UI imports. |
| `src/views` | `view` | Components and screens that bind to a view model. |
| `src/domain` | `domain` | Use cases and domain types the view models call. |
| `src/data` | `data` | Repositories, API clients and storage. |

## feature-sliced@1 (ordered-layers)

**Fits when:** A front-end application (React, Vue, Svelte) organised by business features, where layers from app down to shared may import only lower layers and slices of one layer stay independent.

**Roles:** `app`, `processes`, `pages`*, `widgets`, `features`*, `entities`*, `shared`*

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/app` | `app` | App initialisation: providers, routing, global styles. |
| `src/pages` | `pages` | One slice per page, composed from widgets and features. |
| `src/widgets` | `widgets` | One slice per self-contained UI block that combines features and entities. |
| `src/features` | `features` | One slice per user interaction that brings business value. |
| `src/entities` | `entities` | One slice per business entity: its model, API and UI pieces. |
| `src/shared` | `shared` | Reusable UI kit, libraries and API setup with no business logic. |

## modular-monolith@1 (partitions)

**Fits when:** One deployable split into business modules that may later become services, where modules talk only through each other's public API and share a small kernel.

**Roles:** `shared`, `api`*, `internal`*

**Not a module preset:** it partitions a whole repository into modules. Zoner
applies it when triage reports the repository's modules, and each module then takes
its own layer preset; a dossier module never chooses it (verify reports
`preset_not_draftable`). The layouts show how such a repository is organised.

### Layout: TypeScript, JavaScript

| Folder | Role | What goes there |
|---|---|---|
| `src/modules/billing` | `internal` | One folder per module (billing is an example); its internals are private to it. |
| `src/modules/billing/public` | `api` | The module's public API (or `src/modules/billing/index.ts`); other modules import only this. |
| `src/shared` | `shared` | The shared kernel every module may import; keep it small. |

### Layout: Python

| Folder | Role | What goes there |
|---|---|---|
| `app/modules/billing` (files like `__init__`) | `api` | One package per module (billing is an example); its `__init__.py` is the public API. |
| `app/modules/billing/internal` | `internal` | The module's private implementation; other modules never import it. |
| `app/shared` | `shared` | The shared kernel every module may import; `app` is your import package. |

### Layout: Rust

| Folder | Role | What goes there |
|---|---|---|
| `crates/billing/src` (files like `lib`) | `api` | One crate per module (billing is an example); its `lib.rs` is the public API. |
| `crates/billing/src/internal` | `internal` | The module's private implementation, not re-exported from `lib.rs`. |
| `crates/shared_kernel` | `shared` | The shared kernel crate (a `_shared` or `_kernel` suffix) every module may use. |
