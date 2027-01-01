use super::{FsOp, Notification, Notifier};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::{collections::HashSet, path::PathBuf, sync::mpsc::Sender};

pub(crate) struct NotifyNotifier {
    watcher: Option<RecommendedWatcher>,
}

impl NotifyNotifier {
    pub(crate) fn new() -> Self {
        NotifyNotifier { watcher: None }
    }

    fn convert_op(event_kind: EventKind) -> FsOp {
        let mut fs_op = FsOp::all();
        if !event_kind.is_remove() {
            fs_op.remove(FsOp::REMOVE);
        }

        fs_op
    }
}

impl Notifier for NotifyNotifier {
    fn start_watching(
        &mut self,
        paths: &HashSet<PathBuf>,
        notification_sender: Sender<Notification>,
    ) -> Result<(), super::Error> {
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<Event>| match event {
                Ok(event) => {
                    for path in event.paths {
                        let notification = Notification {
                            path,
                            op: Self::convert_op(event.kind),
                        };
                        if notification_sender.send(notification).is_err() {
                            break;
                        }
                    }
                }
                Err(e) => eprintln!("NotifyNotifier returned a broken event: {e}"),
            })?;

        for path in paths {
            watcher.watch(path, RecursiveMode::Recursive)?;
            println!("Watching path {path:?}");
        }

        // Keep the native watcher alive after all registrations have succeeded.
        self.watcher = Some(watcher);
        Ok(())
    }

    fn stop_watching(&mut self) {
        self.watcher = None;
    }

    fn is_supported(&self) -> bool {
        true
    }
}
