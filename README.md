# nestrs-mapped-types

NestJS-style Patch/Pick/Omit/Intersection metadata over an explicit Rust model.
The source references are `@nestjs/mapped-types` 2.1.1 and, for Swagger
`PartialType`, `@nestjs/swagger` 11.2.7.

## Partial DTO metadata and OpenAPI

Use `PartialType(&base, Default::default())` for explicit validation,
transformation and default metadata. Use `PartialTypeWithSchema` to also
clone an already generated inline OpenAPI object component with its top-level
`required` list removed:

```rust,ignore
let (patch, component) = PartialTypeWithSchema(
    &create_metadata,
    create_openapi_schema.as_object().expect("inline object schema"),
    PartialTypeOptions::default(),
)?;
document["components"]["schemas"]["UpdateThing"] = serde_json::Value::Object(component);
// Point the PATCH request body at this component in the route's Swagger metadata.
let violations = patch.validate_grouped(raw_patch.as_object().expect("JSON object"));
```

Existing field types, descriptions, defaults, nested required lists and refs
remain as supplied. A field becoming omittable does **not** make it
`nullable` in OpenAPI. The base schema is not mutated. Resolve/refine a
root reference or composition explicitly before using the helper; it does not
flatten inherited references. It does not automatically discover DTOs or edit
a route's OpenAPI document.

Default partial validation skips both omitted and explicit null fields.
`PartialTypeOptions { skip_null_properties: Some(false) }` skips only
omission; existing validators receive explicit nulls. Use raw JSON or a typed
patch representation that distinguishes absent, null and value. A plain
`Option<T>` under common Serde defaults cannot make that distinction.
`validate_grouped` groups constraints by property, matching the relevant
class-validator result shape. The existing `validate` keeps its one-result
per failed rule behavior. Only validators defined by this explicit model are
executed; no arbitrary TypeScript decorator reflection or Rust DTO code
generation is implied.

```sh
cargo test --locked --all-features --all-targets
cargo package --locked
```

The release workflow publishes through crates.io Trusted Publishing on
upstream main after tests and packaging.
