use super::*;

#[test]
fn counts_progress() {
    let mut s = State::default();
    s.accounts.insert("a".into(), Account::default());
    s.apply("a", Event::Planned(2));
    s.apply(
        "a",
        Event::Progress {
            path: "big".into(),
            percent: 40,
        },
    );
    assert_eq!(
        (s.accounts["a"].current.as_str(), s.accounts["a"].percent),
        ("big", 40)
    );
    s.apply(
        "a",
        Event::Transfer {
            action: "download",
            path: "big".into(),
            ok: true,
        },
    );
    s.apply(
        "a",
        Event::Transfer {
            action: "delete-local",
            path: "x".into(),
            ok: true,
        },
    );
    let a = &s.accounts["a"];
    assert_eq!((a.planned, a.transferred, a.current.as_str()), (2, 1, ""));
    s.apply("a", Event::Synced);
    assert_eq!(
        (s.accounts["a"].planned, s.accounts["a"].transferred),
        (0, 0)
    );
}

fn state() -> State {
    let mut s = State::default();
    s.accounts.insert("a".into(), Account::default());
    s
}

fn xfer(action: &'static str, ok: bool) -> Event {
    Event::Transfer {
        action,
        path: "p".into(),
        ok,
    }
}

#[test]
fn syncing_sets_status_syncing() {
    let mut s = state();
    s.apply("a", Event::Syncing);
    assert_eq!(s.accounts["a"].status, "syncing");
}

#[test]
fn synced_clears_error_restarts_and_progress() {
    let mut s = state();
    let a = s.accounts.get_mut("a").unwrap();
    (a.error, a.restarts, a.planned, a.percent) = ("boom".into(), 3, 5, 40);
    s.apply("a", Event::Synced);
    let a = &s.accounts["a"];
    assert_eq!((a.status, a.error.as_str(), a.restarts), ("synced", "", 0));
    assert_eq!((a.planned, a.percent), (0, 0));
}

#[test]
fn synced_with_failures_sets_error_status_and_resets_progress() {
    let mut s = state();
    s.apply("a", Event::Planned(4));
    s.apply("a", Event::SyncedWithFailures);
    let a = &s.accounts["a"];
    assert_eq!(a.status, "error");
    assert_eq!(a.error, "Some items couldn't be synced");
    assert_eq!(a.planned, 0);
}

#[test]
fn error_event_sets_status_and_message() {
    let mut s = state();
    s.apply("a", Event::Error("no network".into()));
    assert_eq!(
        (s.accounts["a"].status, s.accounts["a"].error.as_str()),
        ("error", "no network")
    );
}

#[test]
fn signed_out_flags_auth_without_changing_status() {
    let mut s = state();
    s.apply("a", Event::Syncing);
    s.apply("a", Event::SignedOut("reauth".into()));
    let a = &s.accounts["a"];
    assert!(a.needs_auth);
    assert_eq!((a.status, a.error.as_str()), ("syncing", "reauth"));
}

#[test]
fn auth_waiting_changes_nothing() {
    let mut s = state();
    s.apply("a", Event::AuthWaiting);
    let a = &s.accounts["a"];
    assert_eq!((a.status, a.needs_auth, a.error.as_str()), ("", false, ""));
}

#[test]
fn paused_account_ignores_syncing_synced_and_error() {
    let mut s = state();
    let a = s.accounts.get_mut("a").unwrap();
    (a.paused, a.status) = (true, "paused");
    for e in [Event::Syncing, Event::Synced, Event::Error("x".into())] {
        s.apply("a", e);
    }
    let a = &s.accounts["a"];
    assert_eq!((a.status, a.error.as_str()), ("paused", ""));
}

#[test]
fn paused_account_ignores_sign_out_and_failed_summary() {
    let mut s = state();
    s.accounts.get_mut("a").unwrap().paused = true;
    s.apply("a", Event::SignedOut("x".into()));
    s.apply("a", Event::SyncedWithFailures);
    let a = &s.accounts["a"];
    assert!(!a.needs_auth);
    assert_eq!(a.error, "");
}

#[test]
fn paused_account_still_records_transfers() {
    let mut s = state();
    s.accounts.get_mut("a").unwrap().paused = true;
    s.apply("a", xfer("upload", true));
    assert_eq!(s.accounts["a"].transferred, 1);
    assert_eq!(s.recent.len(), 1);
}

#[test]
fn paused_account_still_counts_planned_and_progress() {
    let mut s = state();
    s.accounts.get_mut("a").unwrap().paused = true;
    s.apply("a", Event::Planned(2));
    s.apply(
        "a",
        Event::Progress {
            path: "f".into(),
            percent: 10,
        },
    );
    let a = &s.accounts["a"];
    assert_eq!((a.planned, a.percent, a.current.as_str()), (2, 10, "f"));
}

#[test]
fn planned_counts_accumulate() {
    let mut s = state();
    s.apply("a", Event::Planned(2));
    s.apply("a", Event::Planned(3));
    assert_eq!(s.accounts["a"].planned, 5);
}

#[test]
fn progress_at_hundred_percent_clears_current_file() {
    let mut s = state();
    s.apply(
        "a",
        Event::Progress {
            path: "f".into(),
            percent: 99,
        },
    );
    s.apply(
        "a",
        Event::Progress {
            path: "f".into(),
            percent: 100,
        },
    );
    let a = &s.accounts["a"];
    assert_eq!((a.current.as_str(), a.percent), ("", 0));
}

#[test]
fn only_successful_uploads_downloads_and_conflicts_count_as_transferred() {
    let mut s = state();
    for (action, ok) in [
        ("upload", true),
        ("download", true),
        ("conflict", true),
        ("upload", false),
        ("delete-local", true),
        ("delete-remote", true),
    ] {
        s.apply("a", xfer(action, ok));
    }
    assert_eq!(s.accounts["a"].transferred, 3);
}

#[test]
fn transfer_clears_current_progress_file() {
    let mut s = state();
    s.apply(
        "a",
        Event::Progress {
            path: "f".into(),
            percent: 5,
        },
    );
    s.apply("a", xfer("upload", true));
    assert_eq!(s.accounts["a"].current, "");
}

#[test]
fn recent_lists_newest_first_with_account_and_result() {
    let mut s = state();
    s.apply("a", xfer("upload", true));
    s.apply(
        "a",
        Event::Transfer {
            action: "download",
            path: "d".into(),
            ok: false,
        },
    );
    assert_eq!(s.recent[0]["action"], "download");
    assert_eq!(s.recent[0]["ok"], false);
    assert_eq!(s.recent[0]["account"], "a");
    assert_eq!(s.recent[0]["path"], "d");
    assert_eq!(s.recent[1]["action"], "upload");
}

#[test]
fn recent_is_capped_at_its_maximum_dropping_the_oldest() {
    let mut s = state();
    for i in 0..RECENT_MAX + 25 {
        s.apply(
            "a",
            Event::Transfer {
                action: "upload",
                path: format!("f{i}"),
                ok: true,
            },
        );
    }
    assert_eq!(s.recent.len(), RECENT_MAX);
    assert_eq!(s.recent[0]["path"], format!("f{}", RECENT_MAX + 24));
    assert_eq!(s.recent[RECENT_MAX - 1]["path"], "f25");
}

#[test]
fn recent_is_shared_between_accounts() {
    let mut s = state();
    s.accounts.insert("b".into(), Account::default());
    s.apply("a", xfer("upload", true));
    s.apply("b", xfer("upload", true));
    assert_eq!(
        (
            s.recent[0]["account"].as_str(),
            s.recent[1]["account"].as_str()
        ),
        (Some("b"), Some("a"))
    );
    assert_eq!(s.accounts["a"].transferred, 1);
    assert_eq!(s.accounts["b"].transferred, 1);
}

#[test]
fn reset_progress_zeroes_counters_and_current_file() {
    let mut a = Account {
        planned: 3,
        transferred: 2,
        current: "f".into(),
        percent: 9,
        ..Account::default()
    };
    a.reset_progress();
    assert_eq!(
        (a.planned, a.transferred, a.current.as_str(), a.percent),
        (0, 0, "", 0)
    );
}

#[test]
fn now_is_after_2020() {
    assert!(now() > 1_577_836_800);
}
