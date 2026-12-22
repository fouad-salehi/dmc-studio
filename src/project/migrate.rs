use serde_json::Value;

pub type Migration = fn(&mut Value) -> Result<(), String>;

pub const MIGRATIONS: &[Migration] = &[];

pub fn current_version() -> u32 {
    1 + MIGRATIONS.len() as u32
}

pub fn apply_migrations(
    value: &mut Value,
    from: u32,
    migrations: &[Migration],
) -> Result<u32, String> {
    let current = 1 + migrations.len() as u32;
    if from == 0 {
        return Err("The project has an invalid version number.".to_owned());
    }
    if from > current {
        return Err(format!(
            "This project was made with a newer version of DMC Studio (project version {from}, this program reads up to {current})."
        ));
    }
    let mut version = from;
    while version < current {
        let step = migrations[(version - 1) as usize];
        step(value)?;
        version += 1;
    }
    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rename_old(value: &mut Value) -> Result<(), String> {
        if let Some(object) = value.as_object_mut() {
            if let Some(old) = object.remove("old") {
                object.insert("new".to_owned(), old);
            }
        }
        Ok(())
    }

    fn add_flag(value: &mut Value) -> Result<(), String> {
        if let Some(object) = value.as_object_mut() {
            object.insert("flag".to_owned(), Value::Bool(true));
        }
        Ok(())
    }

    fn broken(_: &mut Value) -> Result<(), String> {
        Err("broken".to_owned())
    }

    #[test]
    fn the_current_version_counts_the_migrations() {
        assert_eq!(current_version(), 1 + MIGRATIONS.len() as u32);
    }

    #[test]
    fn migrations_run_in_order_from_the_old_version() {
        let mut value = serde_json::json!({ "old": 5 });
        let result = apply_migrations(&mut value, 1, &[rename_old, add_flag]).unwrap();
        assert_eq!(result, 3);
        assert_eq!(value["new"], 5);
        assert_eq!(value["flag"], true);
        assert!(value.get("old").is_none());
    }

    #[test]
    fn only_the_missing_migrations_run() {
        let mut value = serde_json::json!({ "old": 5 });
        let result = apply_migrations(&mut value, 2, &[rename_old, add_flag]).unwrap();
        assert_eq!(result, 3);
        assert_eq!(value["old"], 5);
        assert_eq!(value["flag"], true);
    }

    #[test]
    fn the_current_version_needs_nothing() {
        let mut value = serde_json::json!({ "old": 5 });
        assert_eq!(apply_migrations(&mut value, 3, &[rename_old, add_flag]).unwrap(), 3);
        assert_eq!(value["old"], 5);
    }

    #[test]
    fn newer_and_invalid_versions_are_refused() {
        let mut value = serde_json::json!({});
        let newer = apply_migrations(&mut value, 9, &[rename_old]).unwrap_err();
        assert!(newer.contains("newer version"));
        assert!(apply_migrations(&mut value, 0, &[rename_old]).is_err());
    }

    #[test]
    fn a_failing_migration_stops_the_chain() {
        let mut value = serde_json::json!({});
        let error = apply_migrations(&mut value, 1, &[broken, add_flag]).unwrap_err();
        assert_eq!(error, "broken");
        assert!(value.get("flag").is_none());
    }
}