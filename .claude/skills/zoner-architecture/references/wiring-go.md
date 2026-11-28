# Go notes

## Where the architecture shows

- **Composition root:** `main.go` and `cmd/<name>/main.go`, where adapters are
  constructed and passed to services. Wire (`wire.go`), Fx (`fx.Provide`) or plain
  constructors show which implementation fulfils which interface.
- **Packages:** one directory is one package. `internal/` limits who may import a package;
  `pkg/` is often shared code. `go.mod` `module` paths turn imports into repository
  paths, and Zoner resolves them.
- **Interfaces:** Go interfaces are satisfied implicitly. Look for the interface in the
  consumer's package and the struct that implements its methods in the adapter's.
- **Boundaries already declared:** `depguard` or `go-arch-lint` configs, ADRs.

## Mapping pitfalls

- Go selectors are directory-agnostic: `internal/domain`, `pkg/domain` and `domain` all
  map. A directory name such as `handler`, `repository` or `service` decides the role, so
  check the names against [presets.md](presets.md).
- `_test.go` files and `testdata/` are rarely part of a role.
- Generated code (`*.pb.go`, `mock_*.go`) can create edges no one wrote.

## What Zoner checks in Go

- Import checks, type and file naming only: code rules, metrics, function naming and
  structural rules are not available for Go yet (probe, verify and the summary say so).
  Claim boundaries as graph constraints.
- `ext:` matches the module an import resolves to (the longest `go.mod` require prefixing it)
  or the full import path: `ext:k8s.io/utils` is the whole module, `ext:k8s.io/utils/pointer`
  one package of it (not `k8s.io/utils/ptr`), `ext:<path>/**` a package and its subpackages.
  To ban one package, name its path; never widen it to the module. A pattern matching no
  import is warned about, never `keep`.

## Scaffold stubs

One `doc.go` per directory, with the package clause named after the directory:

```go
// Package domain holds entities, value objects and domain rules. Standard library only.
package domain
```

`cmd/<name>/` holds `package main` with a `main()` function that wires the adapters
(the layout's `file: main` is `main.go`). When the module already has a root `main.go`,
that is its composition root and the scaffold proposes no `cmd/` folder. In a greenfield
module both map to `bootstrap`, even under a preset without a composition root
(`layered@1`, `onion@1`).

Hexagonal's Go layout ([presets.md](presets.md)) splits ports and adapters into `in`
(driving) and `out` (driven) packages, one package per adapter; any other
`internal/adapters/<x>` is outbound. An inbound adapter imports `internal/ports/in`, never
the use cases' package: the use case implements the inbound interface and the composition
root hands it to the handler. Each adapter package is a unit of its own and never imports
another (`independent`).
