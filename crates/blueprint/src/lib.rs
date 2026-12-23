pub mod presets;
pub mod schema;
pub mod validate;

pub use presets::{example_anime_blueprint, example_manga_blueprint, example_novel_blueprint};
pub use schema::*;
pub use validate::{Severity, ValidationIssue, ValidationReport};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_blueprints_validate_cleanly() {
        for bp in [
            example_anime_blueprint(),
            example_manga_blueprint(),
            example_novel_blueprint(),
        ] {
            let report = bp.validate();
            assert!(
                report.valid,
                "Expected valid blueprint for {}, issues: {:?}",
                bp.meta.name, report.issues
            );
            let roundtrip = Blueprint::from_json_str(&bp.to_json_pretty().unwrap()).unwrap();
            assert_eq!(bp, roundtrip);
        }
    }

    #[test]
    fn catches_invalid_package_and_missing_vars() {
        let mut bp = example_anime_blueprint();
        bp.meta.id = "invalid".into();
        bp.meta.base_url = "not-a-url".into();
        bp.details.source_var = "does_not_exist".into();
        let report = bp.validate();
        assert!(!report.valid);
        assert!(report.issues.iter().any(|i| i.path == "meta.id"));
        assert!(report.issues.iter().any(|i| i.path == "meta.baseUrl"));
        assert!(report.issues.iter().any(|i| i.path == "details.sourceVar"));
    }
}
