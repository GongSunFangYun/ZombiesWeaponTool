use crate::engine::EngineMsg;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

pub type WatchedPath = Arc<Mutex<Option<PathBuf>>>;

const POLL_INTERVAL: Duration = Duration::from_millis(100);

type Decide = (Option<(PathBuf, Option<SystemTime>)>, bool);

fn decide(
    snap: &Option<(PathBuf, Option<SystemTime>)>,
    path: Option<PathBuf>,
    mtime: Option<SystemTime>,
) -> Decide {
    match (snap, path) {
        (_, None) => (None, false),
        (Some(old), Some(p)) if old.0 == p => {
            if old.1 == mtime {
                (Some((p, mtime)), false)
            } else {
                (Some((p, mtime)), true)
            }
        }
        (_, Some(p)) => (Some((p, mtime)), false),
    }
}

pub fn start_watcher(watched: WatchedPath, tx: Sender<EngineMsg>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut snap: Option<(PathBuf, Option<SystemTime>)> = None;
        loop {
            let (path, mtime) = {
                let w = watched.lock().unwrap();
                match w.as_ref() {
                    Some(p) => {
                        let mt = fs::metadata(p).and_then(|m| m.modified()).ok();
                        (Some(p.clone()), mt)
                    }
                    None => (None, None),
                }
            };

            let (new_snap, notify) = decide(&snap, path, mtime);
            snap = new_snap;
            if notify {
                let _ = tx.send(EngineMsg::ConfigReload);
            }

            thread::sleep(POLL_INTERVAL);
        }
    })
}
#[cfg(test)]
#[path = "../tests/test_watcher.rs"]
mod tests;
