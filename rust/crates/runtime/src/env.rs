use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static DOTENV_LOADED: OnceLock<()> = OnceLock::new();

pub fn ensure_dotenv_loaded() {
    DOTENV_LOADED.get_or_init(|| {
        for env_path in dotenv_candidates() {
            load_env_file(&env_path);
        }
    });
}

fn dotenv_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .map(Path::to_path_buf);
    let rust_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf);

    if let Some(root) = workspace_root {
        candidates.push(root.join(".env"));
    }
    if let Some(root) = rust_root {
        candidates.push(root.join(".env"));
    }

    if let Ok(current_dir) = env::current_dir() {
        for ancestor in current_dir.ancestors() {
            let candidate = ancestor.join(".env");
            if !candidates.iter().any(|existing| existing == &candidate) {
                candidates.push(candidate);
            }
        }
    }

    candidates
}

fn load_env_file(path: &Path) {
    let Ok(contents) = fs::read_to_string(path) else {
        return;
    };

    for raw_line in contents.lines() {
        let mut line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(stripped) = line.strip_prefix("export ") {
            line = stripped.trim();
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        let key = key.trim();
        if key.is_empty() || env::var_os(key).is_some() {
            continue;
        }

        let mut value = value.trim().to_string();
        if value.len() >= 2 {
            let first = value.chars().next();
            let last = value.chars().last();
            if matches!((first, last), (Some('"'), Some('"')) | (Some('\''), Some('\''))) {
                value = value[1..value.len() - 1].to_string();
            }
        }
        env::set_var(key, value);
    }
}

#[cfg(test)]
mod tests {
    use super::{ensure_dotenv_loaded, load_env_file};
    use crate::test_env_lock;
    use std::env;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn load_env_file_sets_missing_values_without_overriding_existing_env() {
        let _lock = test_env_lock();
        env::remove_var("ANTHROPIC_API_KEY");
        env::set_var("ANTHROPIC_BASE_URL", "https://already-set.example");

        let path = unique_test_env_path();
        fs::write(
            &path,
            "ANTHROPIC_API_KEY=test-from-dotenv\nANTHROPIC_BASE_URL=https://dotenv.example\n",
        )
        .expect("write test dotenv");

        load_env_file(&path);

        assert_eq!(env::var("ANTHROPIC_API_KEY").ok().as_deref(), Some("test-from-dotenv"));
        assert_eq!(
            env::var("ANTHROPIC_BASE_URL").ok().as_deref(),
            Some("https://already-set.example")
        );

        env::remove_var("ANTHROPIC_API_KEY");
        env::remove_var("ANTHROPIC_BASE_URL");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn ensure_dotenv_loaded_is_safe_to_call_repeatedly() {
        ensure_dotenv_loaded();
        ensure_dotenv_loaded();
    }

    fn unique_test_env_path() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        env::temp_dir().join(format!("claw-runtime-dotenv-{suffix}.env"))
    }
}
