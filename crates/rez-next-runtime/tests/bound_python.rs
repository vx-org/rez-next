use std::fs;
use std::path::PathBuf;

use rez_next_runtime::{RezRuntime, RezRuntimeError};

const DEFINITION: &str = r#"name = "python"
version = "3.11.4"
variants = [["platform-linux"]]

def commands():
    env.PATH.append("{this.root}/bin")

def post_commands():
    import os
    import os.path
    module_dir = os.path.join(this.root, "python")
    env.PYTHONPATH.append("{this.root}/first")
    for entry in os.listdir(module_dir):
        module_path = os.path.join(module_dir, entry)
        env.PYTHONPATH.append(module_path)
    env.PYTHONPATH.append("{this.root}/last")
"#;

#[tokio::test]
async fn bound_interpreter_lists_the_selected_payload_at_activation_time() {
    let temp = tempfile::tempdir().unwrap();
    let platform = temp.path().join("platform/linux");
    fs::create_dir_all(&platform).unwrap();
    fs::write(
        platform.join("package.py"),
        "name='platform'\nversion='linux'\n",
    )
    .unwrap();
    let base = temp.path().join("python/3.11.4");
    let root = base.join("platform-linux");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("package.py"), DEFINITION).unwrap();
    let session = RezRuntime::new([temp.path()])
        .unwrap()
        .with_parent_environment(Default::default())
        .session();
    assert_eq!(
        session
            .completions()
            .versions("python", "", 2)
            .await
            .unwrap(),
        ["3.11.4"]
    );
    assert!(matches!(
        session.resolve(["python"]).await,
        Err(RezRuntimeError::Environment(_))
    ));
    let library = root.join("python/module's folder");
    fs::create_dir_all(&library).unwrap();
    let result = session.resolve(["python"]).await.unwrap();
    let paths =
        std::env::split_paths(&result.environment()["PYTHONPATH"]).collect::<Vec<PathBuf>>();
    assert_eq!(paths, [root.join("first"), library, root.join("last")]);
    let selected = result.context().get_package("python").unwrap();
    assert_eq!(PathBuf::from(selected.root().unwrap()), root);
}

#[tokio::test]
async fn listing_cannot_escape_the_root_or_omit_other_loop_statements() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("python/3.11.4");
    fs::create_dir_all(&base).unwrap();
    for invalid in [
        DEFINITION.replace("this.root, \"python\"", "this.root, \"..\""),
        DEFINITION.replace(
            "env.PYTHONPATH.append(module_path)",
            "env.PYTHONPATH.append(module_path)\n        stop('unsupported')",
        ),
        DEFINITION.replace(
            "os.path.join(module_dir, entry)",
            "os.path.join(module_dir, 'fixed')",
        ),
    ] {
        fs::write(base.join("package.py"), invalid).unwrap();
        let runtime = RezRuntime::new([temp.path()]).unwrap();
        assert!(matches!(
            runtime.resolve(["python"]).await,
            Err(RezRuntimeError::Repository(_))
        ));
    }
}
