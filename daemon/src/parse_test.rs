use super::*;

fn transfer(action: &'static str, path: &str, ok: bool) -> Option<Event> {
    Some(Event::Transfer {
        action,
        path: path.into(),
        ok,
    })
}

#[test]
fn parses_onedrive_lines() {
    assert_eq!(
        parse("Uploading new file: ./Docs/a b.txt ... done"),
        transfer("upload", "./Docs/a b.txt", true)
    );
    assert_eq!(
        parse("Uploading modified file: x.md ... failed!"),
        transfer("upload", "x.md", false)
    );
    assert_eq!(
        parse("...Downloading file: Photos/p.jpg ... done\n"),
        transfer("download", "Photos/p.jpg", true)
    );
    assert_eq!(
        parse("Deleting local file: old.txt"),
        transfer("delete-local", "old.txt", true)
    );
    assert_eq!(
        parse("Deleting item from Microsoft OneDrive: ./gone"),
        transfer("delete-remote", "./gone", true)
    );
    assert_eq!(
        parse("Uploading new file: ./db-pc-safeBackup-0003.kdbx ... done"),
        transfer("conflict", "./db-pc-safeBackup-0003.kdbx", true)
    );
    assert_eq!(
        parse("Starting a sync with Microsoft OneDrive"),
        Some(Event::Syncing)
    );
    assert_eq!(
        parse("Sync with Microsoft OneDrive is complete"),
        Some(Event::Synced)
    );
    assert_eq!(
        parse(
            "Sync with Microsoft OneDrive has completed, however there are items that failed to sync."
        ),
        Some(Event::SyncedWithFailures)
    );
    assert_eq!(
        parse("ERROR: Unable to reach the Microsoft OneDrive API"),
        Some(Event::Error(
            "Unable to reach the Microsoft OneDrive API".into()
        ))
    );
    let reauth = "You will need to issue a --reauth and re-authorise this client to obtain a fresh auth token.";
    assert_eq!(parse(reauth), Some(Event::SignedOut(reauth.into())));
    assert_eq!(
        parse(
            "Client requires authentication before proceeding. Waiting for --auth-files elements to be available."
        ),
        Some(Event::AuthWaiting)
    );
    assert_eq!(
        parse("Downloading: Videos/big.mp4 ... 45%  |  ETA    00:00:12"),
        Some(Event::Progress {
            path: "Videos/big.mp4".into(),
            percent: 45
        })
    );
    assert_eq!(
        parse("Uploading: ./a ... b.iso ... 100% | DONE in 00:01:02"),
        Some(Event::Progress {
            path: "./a ... b.iso".into(),
            percent: 100
        })
    );
    assert_eq!(
        parse("Number of items to download from Microsoft OneDrive: 12"),
        Some(Event::Planned(12))
    );
    assert_eq!(
        parse("New items to upload to Microsoft OneDrive: 3"),
        Some(Event::Planned(3))
    );
    assert_eq!(
        parse_quota("Used:      0.15 GB (161061273 bytes)"),
        Some(("Used", 161061273))
    );
    assert_eq!(
        parse_quota("Total:     5 GB (5368709120 bytes)"),
        Some(("Total", 5368709120))
    );
    assert_eq!(parse_quota("Deleted:   0 GB (0 bytes)"), None);
    // in-progress transfer without result, and noise
    assert_eq!(parse("Downloading file: big.iso ... "), None);
    assert_eq!(parse("Processing API Response Bundle: 1"), None);
}

fn progress(path: &str, percent: u32) -> Option<Event> {
    Some(Event::Progress {
        path: path.into(),
        percent,
    })
}

#[test]
fn uploads_modified_file_is_an_upload() {
    assert_eq!(
        parse("Uploading modified file: a.txt ... done"),
        transfer("upload", "a.txt", true)
    );
}

#[test]
fn failed_download_is_reported_not_ok() {
    assert_eq!(
        parse("Downloading file: a.txt ... failed!"),
        transfer("download", "a.txt", false)
    );
}

#[test]
fn download_with_safe_backup_name_is_not_a_conflict() {
    assert_eq!(
        parse("Downloading file: x-pc-safeBackup-0001.txt ... done"),
        transfer("download", "x-pc-safeBackup-0001.txt", true)
    );
}

#[test]
fn failed_safe_backup_upload_is_a_failed_conflict() {
    assert_eq!(
        parse("Uploading new file: x-pc-safeBackup-0001.txt ... failed!"),
        transfer("conflict", "x-pc-safeBackup-0001.txt", false)
    );
}

#[test]
fn upload_without_result_is_ignored() {
    assert_eq!(parse("Uploading new file: a.txt ... "), None);
    assert_eq!(parse("Uploading modified file: a.txt"), None);
}

#[test]
fn all_delete_messages_map_to_their_action() {
    for (line, action) in [
        (
            "Deleting online file from Microsoft OneDrive: f",
            "delete-remote",
        ),
        (
            "Deleting online folder from Microsoft OneDrive: d",
            "delete-remote",
        ),
        ("Deleting local directory: d", "delete-local"),
        (
            "Moving this local file to the configured 'Recycle Bin': f",
            "delete-local",
        ),
    ] {
        let path = &line[line.rfind(": ").unwrap() + 2..];
        assert_eq!(parse(line), transfer(action, path, true), "{line}");
    }
}

#[test]
fn delete_with_done_suffix_strips_the_suffix() {
    assert_eq!(
        parse("Deleting local file: old.txt ... done"),
        transfer("delete-local", "old.txt", true)
    );
}

#[test]
fn delete_with_failed_suffix_is_not_ok() {
    assert_eq!(
        parse("Deleting local file: old.txt ... failed!"),
        transfer("delete-local", "old.txt", false)
    );
}

#[test]
fn trailing_whitespace_and_crlf_are_trimmed() {
    assert_eq!(
        parse("Uploading new file: a.txt ... done  \r\n"),
        transfer("upload", "a.txt", true)
    );
}

#[test]
fn progress_dots_before_a_message_are_skipped() {
    assert_eq!(
        parse("....Sync with Microsoft OneDrive is complete"),
        Some(Event::Synced)
    );
}

#[test]
fn syncing_changes_message_means_syncing() {
    assert_eq!(
        parse("Syncing changes from Microsoft OneDrive ..."),
        Some(Event::Syncing)
    );
}

#[test]
fn failed_sync_summary_is_not_mistaken_for_complete() {
    let line =
        "Sync with Microsoft OneDrive has completed, however there are items that failed to sync.";
    assert_eq!(parse(line), Some(Event::SyncedWithFailures));
}

#[test]
fn planned_counts_cover_all_three_announcements() {
    assert_eq!(
        parse("Changed local items to upload to Microsoft OneDrive: 7"),
        Some(Event::Planned(7))
    );
    assert_eq!(
        parse("Number of items to download from Microsoft OneDrive: 0"),
        Some(Event::Planned(0))
    );
}

#[test]
fn planned_with_non_numeric_count_is_ignored() {
    assert_eq!(
        parse("New items to upload to Microsoft OneDrive: many"),
        None
    );
}

#[test]
fn progress_below_hundred_keeps_path_and_percent() {
    assert_eq!(
        parse("Uploading: a/b.iso ... 7%  |  ETA 00:10:00"),
        progress("a/b.iso", 7)
    );
}

#[test]
fn progress_with_done_tail_parses_percent() {
    assert_eq!(
        parse("Downloading: v.mp4 ... 100% | DONE in 00:00:03"),
        progress("v.mp4", 100)
    );
}

#[test]
fn progress_without_separator_is_ignored() {
    assert_eq!(parse("Downloading: v.mp4"), None);
}

#[test]
fn progress_with_non_numeric_percent_is_ignored() {
    assert_eq!(parse("Downloading: v.mp4 ... soon%"), None);
    assert_eq!(parse("Downloading: v.mp4 ... done"), None);
}

#[test]
fn error_prefix_in_the_middle_of_a_line_is_found() {
    assert_eq!(
        parse("....ERROR: disk full"),
        Some(Event::Error("disk full".into()))
    );
}

#[test]
fn lowercase_error_is_ignored() {
    assert_eq!(parse("error: nothing"), None);
}

#[test]
fn reauth_hint_wins_over_error_prefix_and_loses_the_prefix() {
    assert_eq!(
        parse("ERROR: please issue a --reauth now"),
        Some(Event::SignedOut("please issue a --reauth now".into()))
    );
}

#[test]
fn empty_and_blank_lines_are_ignored() {
    assert_eq!(parse(""), None);
    assert_eq!(parse("   \t"), None);
}

#[test]
fn near_miss_messages_are_ignored() {
    assert_eq!(parse("Starting a sync"), None);
    assert_eq!(parse("Sync with Microsoft OneDrive"), None);
    assert_eq!(parse("Uploading file: a ... done"), None);
}

#[test]
fn quota_with_decimal_gb_parses_bytes() {
    assert_eq!(
        parse_quota("Total:     1.00 TB (1099511627776 bytes)"),
        Some(("Total", 1_099_511_627_776))
    );
}

#[test]
fn quota_without_colon_is_ignored() {
    assert_eq!(parse_quota("Used 5 GB (5 bytes)"), None);
}

#[test]
fn quota_without_parenthesis_is_ignored() {
    assert_eq!(parse_quota("Used: 5 GB"), None);
}

#[test]
fn quota_with_non_numeric_bytes_is_ignored() {
    assert_eq!(parse_quota("Used: 5 GB (lots bytes)"), None);
}

#[test]
fn quota_with_trailing_text_is_ignored() {
    assert_eq!(parse_quota("Used: 5 GB (5 bytes) extra"), None);
}

#[test]
fn quota_key_is_case_sensitive_and_limited_to_total_and_used() {
    assert_eq!(parse_quota("total: 5 GB (5 bytes)"), None);
    assert_eq!(parse_quota("Remaining: 5 GB (5 bytes)"), None);
}

#[test]
fn quota_negative_bytes_are_ignored() {
    assert_eq!(parse_quota("Used: -1 GB (-1 bytes)"), None);
}
