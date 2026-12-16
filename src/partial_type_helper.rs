//! Port of upstream `lib/partial-type.helper.ts`.

use crate::mapped_type_interface::MappedType;
use crate::type_helpers_utils::{
    applyIsOptionalDecorator, applyValidateIfDefinedDecorator, inherit_fields,
    inheritTransformationMetadata, inheritValidationMetadata,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PartialTypeOptions {
    pub skip_null_properties: Option<bool>,
}

pub fn PartialType(class_ref: &MappedType, options: PartialTypeOptions) -> MappedType {
    let mut partial_class_type = MappedType::new(format!("Partial{}", class_ref.name));
    inherit_fields(class_ref, &mut partial_class_type, None);

    let property_keys = inheritValidationMetadata(class_ref, &mut partial_class_type, None);
    inheritTransformationMetadata(class_ref, &mut partial_class_type, None, true);

    if let Some(property_keys) = property_keys {
        for key in property_keys {
            if options.skip_null_properties == Some(false) {
                applyValidateIfDefinedDecorator(&mut partial_class_type, &key);
            } else {
                applyIsOptionalDecorator(&mut partial_class_type, &key);
            }
        }
    }

    partial_class_type
}

/// Make Swagger-inherited top-level properties optional on an explicit inline
/// object schema while preserving the mapped validation metadata.
pub fn PartialTypeWithSchema(
    class_ref: &MappedType,
    schema: &serde_json::Map<String, serde_json::Value>,
    options: PartialTypeOptions,
) -> Result<(MappedType, serde_json::Map<String, serde_json::Value>), PartialTypeSchemaError> {
    if schema.get("type").and_then(serde_json::Value::as_str) != Some("object")
        || schema
            .get("properties")
            .is_some_and(|props| !props.is_object())
        || [
            "$ref",
            "allOf",
            "anyOf",
            "oneOf",
            "not",
            "if",
            "then",
            "else",
            "dependentRequired",
            "dependentSchemas",
        ]
        .iter()
        .any(|key| schema.contains_key(*key))
    {
        return Err(PartialTypeSchemaError);
    }
    let mut partial = schema.clone();
    partial.remove("required");
    Ok((PartialType(class_ref, options), partial))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartialTypeSchemaError;

impl std::fmt::Display for PartialTypeSchemaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "PartialType needs an inline object schema without root references or composition"
        )
    }
}

impl std::error::Error for PartialTypeSchemaError {}
