use mapped_types::{
    MappedField, MappedType, PartialTypeOptions, PartialTypeWithSchema, ValidationRule,
};
use serde_json::json;

fn create_model() -> MappedType {
    MappedType::new("CreateFixture")
        .with_field(MappedField::new("name").with_initializer("initial"))
        .with_field(MappedField::new("description"))
        .with_field(MappedField::new("item"))
        .with_validation("name", ValidationRule::IsString)
        .with_validation("name", ValidationRule::MinLength(3))
        .with_validation("description", ValidationRule::IsString)
}

#[test]
fn swagger_partial_preserves_exact_field_documents_but_drops_top_level_required_only() {
    let base = json!({
        "type":"object",
        "description":"Synthetic create DTO",
        "required":["name","item"],
        "properties":{
            "name":{"type":"string","minLength":3,"default":"initial","description":"Public fixture"},
            "description":{"type":"string","nullable":true},
            "item":{"$ref":"#/components/schemas/NestedFixture"},
            "inline":{"type":"object","required":["id"],"properties":{"id":{"type":"string"}}}
        }
    });
    let schema = base.as_object().unwrap();
    let (partial, output) =
        PartialTypeWithSchema(&create_model(), schema, Default::default()).unwrap();
    assert!(!output.contains_key("required"));
    assert_eq!(output["description"], schema["description"]);
    assert_eq!(output["properties"], schema["properties"]);
    assert!(output["properties"]["name"].get("nullable").is_none());
    assert_eq!(schema["required"], json!(["name", "item"]));
    assert_eq!(partial.default_instance()["name"], "initial");
    let invalid_kind =
        json!({"type":"object","allOf":[{"$ref":"#/components/schemas/CreateFixture"}]});
    assert!(
        PartialTypeWithSchema(
            &create_model(),
            invalid_kind.as_object().unwrap(),
            Default::default()
        )
        .is_err()
    );
}

#[test]
fn optional_validation_distinguishes_absence_and_null_and_groups_constraints() {
    let schema = json!({"type":"object","properties":{"name":{"type":"string"}}});
    let schema = schema.as_object().unwrap();
    let (default, _) = PartialTypeWithSchema(&create_model(), schema, Default::default()).unwrap();
    let (no_null, _) = PartialTypeWithSchema(
        &create_model(),
        schema,
        PartialTypeOptions {
            skip_null_properties: Some(false),
        },
    )
    .unwrap();
    for valid in [json!({}), json!({"name":null}), json!({"name":"valid"})] {
        assert!(
            default
                .validate_grouped(valid.as_object().unwrap())
                .is_empty()
        );
    }
    assert!(
        no_null
            .validate_grouped(json!({}).as_object().unwrap())
            .is_empty()
    );
    let payload = json!({"name": null, "description":42});
    let payload = payload.as_object().unwrap();
    let grouped = no_null.validate_grouped(payload);
    assert_eq!(grouped.len(), 2);
    assert_eq!(grouped[0].property_name, "name");
    assert_eq!(
        grouped[0]
            .constraints
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["isString", "minLength"]
    );
    assert_eq!(grouped[1].property_name, "description");
    assert_eq!(no_null.validate(payload).len(), 3);
}
