# TypeScript and JavaScript notes

## Where the architecture shows

- **Composition root:** `src/main.ts`, `src/index.ts`, `src/server.ts`, `src/app.ts`, or
  the framework's bootstrap (NestJS `main.ts` and `@Module` providers, Next.js
  `app/`/`pages/`, Express app factories). Map it as `bootstrap` (or the preset's
  equivalent): it may import everything.
- **Dependency injection:** NestJS modules, InversifyJS or tsyringe containers. The
  bindings show which interface (port) each implementation (adapter) fulfils.
- **Boundaries already declared:** `.dependency-cruiser.*` rules, eslint
  `boundaries/element-types` or `import/no-restricted-paths`, Nx `project.json` tags and
  `@nx/enforce-module-boundaries`. These are declared intent: cite them.
- **Workspaces:** `package.json` `workspaces`, `pnpm-workspace.yaml`, `nx.json`,
  `turbo.json`. Each package is usually its own module.
- **Path aliases:** `tsconfig.json` `paths` and `baseUrl`; Zoner resolves them, so
  `@app/domain` imports count as imports of `src/domain`.

## Mapping pitfalls

- A barrel (`index.ts` re-exporting a folder) makes every importer depend on the whole
  folder; map it with its folder.
- Type-only imports (`import type`) still count as dependencies.
- Tests (`*.test.ts`, `__tests__/`), stories and fixtures are rarely part of a role.

## Scaffold stubs

One `index.ts` (or `index.js`) per folder:

```ts
// Domain: entities, value objects and domain rules. No framework or IO imports.
export {};
```

For a role that selects by file name (a `file` in the layout, such as
`LoginPresenter`), create that file instead of `index.ts`.
