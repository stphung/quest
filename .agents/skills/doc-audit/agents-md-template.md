# Writing a module guide

Help the next agent make one safe change. Link to the owning spec and the Rust functions that implement it. Give file paths relative to the guide and run test commands from the workspace root.

```markdown
# Module name

Start with [behavior](../../openspec/specs/capability/spec.md) and [function_name](logic.rs).

- Trace the real caller, state change and downstream consumer.
- Explain the easy-to-miss failure and how to prevent it.
- For extensions, link the existing checklist or give the steps unique to this module.

**Verify** with `cargo test --test suite_name`. Exercise the boundary that could regress.
```

Adapt the shape to the module. Name the actual suite or filter. Include integration points, local constraints and actionable checks. Link shared rules once. Leave out file catalogs, type lists, balance tables and repeated root instructions. A new file alone needs no guide change.
