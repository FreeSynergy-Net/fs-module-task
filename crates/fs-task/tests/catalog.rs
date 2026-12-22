//! The catalog the crate carries is the sheet's catalog: it names the module and the kind, and every owned part has its kind.
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_task::CATALOG).expect("the catalog is JSON")
}

#[test]
fn the_catalog_names_the_module_and_the_task_kind() {
    let c = catalog();
    assert_eq!(c["module"], "task");
    let kinds: Vec<&str> = c["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .map(|k| k["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(
        kinds,
        ["tasks", "task-dependencies", "task-steps", "task-outcomes"]
    );
}

#[test]
fn the_owned_parts_have_no_write_words_of_their_own() {
    let c = catalog();
    for k in c["kinds"].as_array().expect("kinds") {
        if k["kind"] != "tasks" {
            assert!(
                k["sets"].as_array().is_none_or(Vec::is_empty),
                "{} must not join write words",
                k["kind"]
            );
        }
    }
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("the generated catalog");
    assert_eq!(
        fs_task::CATALOG,
        generated,
        "run `fs-blueprint commands` and copy catalog/commands.json to crates/fs-task/data/"
    );
}
