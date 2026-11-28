# Python notes

## Where the architecture shows

- **Composition root:** `__main__.py`, `wsgi.py`/`asgi.py`, an app factory
  (`create_app()` in Flask, the `FastAPI()` instance and its routers), Django
  `settings.py` (`INSTALLED_APPS`) and `urls.py`. Map it as `bootstrap` (or the preset's
  equivalent).
- **Dependency injection:** `dependency-injector` containers, FastAPI `Depends`,
  constructor arguments typed with a `Protocol` or `ABC`. The bindings show which
  implementation fulfils which port.
- **Boundaries already declared:** import-linter contracts (`[tool.importlinter]` in
  `pyproject.toml` or `.importlinter`), and `tach.toml`. These are declared intent: cite
  them.
- **Packages:** the import package is the folder with `__init__.py` under the repository
  root or under `src/`. Selectors such as `*/domain/**` match one package level, so
  `app/domain/x.py` maps and `src/app/domain/x.py` may need an explicit `path:` selector.

## Mapping pitfalls

- Imports inside functions and `TYPE_CHECKING` blocks are still dependencies.
- Django apps mix models, views and services in one folder; map by module file
  (`models.py`, `views.py`) when the preset does.
- `conftest.py`, `tests/` and migrations are rarely part of a role.

## Scaffold stubs

One `__init__.py` per package folder, the parent packages included (`app/__init__.py`,
`app/ports/__init__.py`), with a docstring:

```python
"""Domain: entities, value objects and domain rules. No framework or IO imports."""
```

Replace `app` in the layout with the project's import package name. For a role that
selects by file name (a `file` in the layout), create that module.

Package names must be importable: `in` is a Python keyword, so the layouts use
`inbound` and `outbound` (`app/ports/inbound`, `app/adapters/inbound/http`). The
`__init__.py` files of folders that hold no role of their own (`app/`, `app/ports/`,
`app/adapters/inbound/`) only declare packages: a greenfield capture maps them to
`bootstrap`. Keep them free of logic and of imports from the roles below them.
