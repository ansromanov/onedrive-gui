use super::*;

#[test]
fn reads_sync_dir() {
    let dir = std::env::temp_dir().join(format!("odg-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("config"),
        "# sync_dir = \"/nope\"\nsync_dir_permissions = \"700\"\nsync_dir = \"/data/od\"\n",
    )
    .unwrap();
    assert_eq!(sync_dir(&dir), "/data/od");
    std::fs::write(dir.join("config"), "sync_dir = \"~/OneDrive_x\"\n").unwrap();
    assert_eq!(sync_dir(&dir), home().join("OneDrive_x").to_string_lossy());
    std::fs::remove_file(dir.join("config")).unwrap();
    assert_eq!(sync_dir(&dir), home().join("OneDrive").to_string_lossy());
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn rewrites_config_keeping_user_lines() {
    let old = "# comment\nsync_dir = \"~/OD\"\nskip_dir = \"Temp|*.cache\"\nskip_dir = \"/Old\"\nmonitor_interval = \"300\"\n";
    let ex: BTreeSet<String> = ["Music".to_string()].into();
    assert_eq!(
        rewrite_config(old, None, &ex),
        "# comment\nsync_dir = \"~/OD\"\nskip_dir = \"Temp|*.cache\"\nmonitor_interval = \"300\"\nskip_dir = \"/Music\"\n"
    );
    assert_eq!(
        rewrite_config(old, Some("/data/od"), &BTreeSet::new()),
        "# comment\nskip_dir = \"Temp|*.cache\"\nmonitor_interval = \"300\"\nsync_dir = \"/data/od\"\n"
    );
    assert_eq!(managed_exclude("skip_dir = \"/Docs\""), Some("Docs".into()));
    assert_eq!(managed_exclude("skip_dir = \"/Docs/Sub\""), None);
    assert_eq!(managed_exclude("skip_dir = \"Docs\""), None);
    assert!(!valid_folder_name("a|b") && !valid_folder_name("x*") && valid_folder_name("My Files"));
    assert!(
        valid_account_name("me@outlook.com")
            && !valid_account_name("../x")
            && !valid_account_name(".hidden")
    );
    assert!(!valid_account_name("a b") && !valid_account_name(""));
}

#[test]
fn checks_new_sync_dir() {
    let dir = std::env::temp_dir().join(format!("odg-sd-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("empty")).unwrap();
    std::fs::write(dir.join("file"), "x").unwrap();
    let d = dir.to_string_lossy().into_owned();
    assert!(check_new_sync_dir(&format!("{d}/empty"), &[]).is_ok());
    assert!(check_new_sync_dir(&format!("{d}/missing"), &[]).is_ok());
    assert!(check_new_sync_dir(&d, &[]).is_err()); // not empty
    assert!(check_new_sync_dir("relative/path", &[]).is_err());
    assert!(check_new_sync_dir(&format!("{d}/empty"), std::slice::from_ref(&d)).is_err()); // inside another account's
    std::fs::remove_dir_all(&dir).unwrap();
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("odg-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| s.to_string()).collect()
}

#[test]
fn config_value_reads_quoted_and_bare_values() {
    assert_eq!(
        config_value("sync_dir = \"/a b\"", "sync_dir"),
        Some("/a b".into())
    );
    assert_eq!(config_value("sync_dir=/a", "sync_dir"), Some("/a".into()));
    assert_eq!(
        config_value("   sync_dir   =   \"/a\"  ", "sync_dir"),
        Some("/a".into())
    );
}

#[test]
fn config_value_ignores_comments_and_longer_keys() {
    assert_eq!(config_value("# sync_dir = \"/a\"", "sync_dir"), None);
    assert_eq!(
        config_value("sync_dir_permissions = \"700\"", "sync_dir"),
        None
    );
    assert_eq!(config_value("sync_dir", "sync_dir"), None);
}

#[test]
fn sync_dir_last_assignment_wins() {
    let d = tmp("last");
    std::fs::write(
        d.join("config"),
        "sync_dir = \"/one\"\nsync_dir = \"/two\"\n",
    )
    .unwrap();
    assert_eq!(sync_dir(&d), "/two");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn sync_dir_without_tilde_slash_is_kept_literally() {
    let d = tmp("tilde");
    std::fs::write(d.join("config"), "sync_dir = \"~other/x\"\n").unwrap();
    assert_eq!(sync_dir(&d), "~other/x");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn sync_dir_defaults_when_config_has_no_sync_dir() {
    let d = tmp("nodir");
    std::fs::write(d.join("config"), "monitor_interval = \"300\"\n").unwrap();
    assert_eq!(sync_dir(&d), home().join("OneDrive").to_string_lossy());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn excluded_folders_lists_only_managed_lines() {
    let d = tmp("excl");
    std::fs::write(
        d.join("config"),
        "skip_dir = \"/B\"\nskip_dir = \"/A\"\nskip_dir = \"*.tmp\"\nskip_dir = \"/x/y\"\n# skip_dir = \"/C\"\n",
    )
    .unwrap();
    assert_eq!(excluded_folders(&d), set(&["A", "B"]));
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn excluded_folders_of_missing_config_is_empty() {
    let d = tmp("excl-missing");
    assert!(excluded_folders(&d).is_empty());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn managed_exclude_rejects_pattern_syntax_and_empty_name() {
    assert_eq!(managed_exclude("skip_dir = \"/a|b\""), None);
    assert_eq!(managed_exclude("skip_dir = \"/a*\""), None);
    assert_eq!(managed_exclude("skip_dir = \"/\""), None);
    assert_eq!(managed_exclude("sync_dir = \"/a\""), None);
}

#[test]
fn managed_exclude_accepts_names_with_spaces() {
    assert_eq!(
        managed_exclude("skip_dir = \"/My Files\""),
        Some("My Files".into())
    );
}

#[test]
fn folder_name_rejects_each_special_character() {
    for bad in ["", "a/b", "a|b", "a*", "a?", "a\"b"] {
        assert!(!valid_folder_name(bad), "{bad:?}");
    }
    assert!(valid_folder_name("Ünïcode folder"));
}

#[test]
fn account_name_rejects_slash_space_and_leading_dot() {
    for bad in ["", ".a", "a/b", "a b", "a\\b", "a:b", "..", "é"] {
        assert!(!valid_account_name(bad), "{bad:?}");
    }
}

#[test]
fn account_name_accepts_email_like_names() {
    for good in ["me@outlook.com", "a_b-c+d", "x", "A1"] {
        assert!(valid_account_name(good), "{good:?}");
    }
}

#[test]
fn account_name_length_limit_is_100() {
    assert!(valid_account_name(&"a".repeat(100)));
    assert!(!valid_account_name(&"a".repeat(101)));
}

#[test]
fn rewrite_replaces_every_sync_dir_line() {
    let old = "sync_dir = \"/a\"\nsync_dir = \"/b\"\n";
    assert_eq!(
        rewrite_config(old, Some("/c"), &BTreeSet::new()),
        "sync_dir = \"/c\"\n"
    );
}

#[test]
fn rewrite_keeps_commented_sync_dir() {
    assert_eq!(
        rewrite_config("# sync_dir = \"/a\"\n", Some("/c"), &BTreeSet::new()),
        "# sync_dir = \"/a\"\nsync_dir = \"/c\"\n"
    );
}

#[test]
fn rewrite_without_new_dir_keeps_sync_dir() {
    assert_eq!(
        rewrite_config("sync_dir = \"/a\"\n", None, &BTreeSet::new()),
        "sync_dir = \"/a\"\n"
    );
}

#[test]
fn rewrite_of_empty_config_writes_only_new_lines() {
    assert_eq!(
        rewrite_config("", Some("/c"), &set(&["B", "A"])),
        "sync_dir = \"/c\"\nskip_dir = \"/A\"\nskip_dir = \"/B\"\n"
    );
}

#[test]
fn rewrite_of_empty_config_with_nothing_to_add_is_one_newline() {
    assert_eq!(rewrite_config("", None, &BTreeSet::new()), "\n");
}

#[test]
fn rewrite_does_not_duplicate_existing_managed_lines() {
    let old = "skip_dir = \"/A\"\n";
    assert_eq!(
        rewrite_config(old, None, &set(&["A"])),
        "skip_dir = \"/A\"\n"
    );
}

#[test]
fn rewrite_is_idempotent() {
    let ex = set(&["A"]);
    let once = rewrite_config("skip_dir = \"*.tmp\"\n", Some("/c"), &ex);
    assert_eq!(rewrite_config(&once, Some("/c"), &ex), once);
}

#[test]
fn rewrite_handles_missing_final_newline() {
    assert_eq!(
        rewrite_config("a = \"1\"", None, &set(&["X"])),
        "a = \"1\"\nskip_dir = \"/X\"\n"
    );
}

#[test]
fn new_sync_dir_with_quote_is_rejected() {
    assert!(check_new_sync_dir("/tmp/a\"b", &[]).is_err());
}

#[test]
fn new_sync_dir_relative_is_rejected_with_the_path_in_message() {
    let e = check_new_sync_dir("rel/dir", &[]).unwrap_err();
    assert!(e.contains("rel/dir"), "{e}");
}

#[test]
fn new_sync_dir_non_empty_is_rejected() {
    let d = tmp("nonempty");
    std::fs::write(d.join("f"), "x").unwrap();
    let e = check_new_sync_dir(&d.to_string_lossy(), &[]).unwrap_err();
    assert!(e.contains("empty"), "{e}");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn new_sync_dir_that_is_a_file_is_rejected() {
    let d = tmp("isfile");
    std::fs::write(d.join("f"), "x").unwrap();
    assert!(check_new_sync_dir(&d.join("f").to_string_lossy(), &[]).is_err());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn new_sync_dir_inside_another_is_rejected() {
    let others = ["/nonexistent-odg/a".to_string()];
    assert!(check_new_sync_dir("/nonexistent-odg/a/b", &others).is_err());
}

#[test]
fn new_sync_dir_containing_another_is_rejected() {
    let others = ["/nonexistent-odg/a/b".to_string()];
    assert!(check_new_sync_dir("/nonexistent-odg/a", &others).is_err());
}

#[test]
fn new_sync_dir_equal_to_another_is_rejected() {
    let others = ["/nonexistent-odg/a".to_string()];
    assert!(check_new_sync_dir("/nonexistent-odg/a", &others).is_err());
}

#[test]
fn new_sync_dir_sharing_only_a_name_prefix_is_allowed() {
    let others = ["/nonexistent-odg/od".to_string()];
    assert!(check_new_sync_dir("/nonexistent-odg/odx", &others).is_ok());
}

#[test]
fn signed_in_needs_a_non_empty_token() {
    let d = tmp("token");
    assert!(!signed_in(&d));
    std::fs::write(d.join("refresh_token"), "").unwrap();
    assert!(!signed_in(&d));
    std::fs::write(d.join("refresh_token"), "t").unwrap();
    assert!(signed_in(&d));
    std::fs::remove_dir_all(&d).unwrap();
}
