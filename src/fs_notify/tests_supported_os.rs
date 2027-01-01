use super::*;
use std::fs;
use std::time::Instant;

#[test]
fn watch_reports_files_in_subdirectories() {
    let mut watcher = notify_notifier::NotifyNotifier::new();
    assert!(watcher.is_supported());

    let root = std::env::temp_dir().join(format!("fs-librarian-watch-{}", std::process::id()));
    let nested = root.join("nested directory");
    let file = nested.join("new file.txt");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&nested).unwrap();

    let (sender, receiver) = channel();
    watcher
        .start_watching(&HashSet::from([root.clone()]), sender)
        .unwrap();
    fs::write(&file, "content").unwrap();

    let expected = fs::canonicalize(&file).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let event = receiver
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("expected a notification for the nested file");
        if !event.op.contains(FsOp::REMOVE)
            && fs::canonicalize(&event.path).is_ok_and(|path| path == expected)
        {
            break;
        }
    }

    watcher.stop_watching();
    fs::remove_file(file).unwrap();
    fs::remove_dir(nested).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn watch_reports_registration_errors() {
    let missing = std::env::temp_dir().join(format!("fs-librarian-missing-{}", std::process::id()));
    let (sender, _) = channel();
    let mut watcher = notify_notifier::NotifyNotifier::new();
    assert!(watcher
        .start_watching(&HashSet::from([missing]), sender)
        .is_err());
}

#[test]
fn notify_ttl_is_per_path() {
    let config = Some(FsWatch {
        min_command_exec_freq: Some(60),
    });
    let (sender, _) = channel();
    let (mut watcher, _) = Notify::new(&config, HashSet::new(), sender).unwrap();
    assert!(watcher.should_notify("first"));
    watcher.record_notify("first");
    assert!(!watcher.should_notify("first"));
    assert!(watcher.should_notify("second"));
}
