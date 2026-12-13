//! One worker, only the latest request pending. A stale job owns neither
//! the mixer nor the current selection, so cannot turn music back on after
//! Back, a second selection, starting a game, or a change in audio focus.
use super::{Clip, Prepared};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

type Reply = Result<Prepared, String>;
struct Job {
    id: usize,
    cached: Option<Clip>,
    send: Sender<Reply>,
}
pub(super) struct Worker {
    jobs: Sender<Job>,
    pending: Option<(usize, Receiver<Reply>)>,
}
impl Worker {
    pub(super) fn new() -> Option<Self> {
        let (jobs, rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("song-preview".into())
            .spawn(move || {
                while let Ok(next) = rx.recv() {
                    let job = rx.try_iter().last().unwrap_or(next);
                    let result = Prepared::load(job.id, job.cached, true);
                    let _ = job.send.send(result);
                }
            })
            .ok()?;
        Some(Self {
            jobs,
            pending: None,
        })
    }
    pub(super) fn request(&mut self, id: usize, cached: Option<Clip>) -> bool {
        if self
            .pending
            .as_ref()
            .is_some_and(|(current, _)| *current == id)
        {
            return true;
        }
        let (send, reply) = mpsc::channel();
        self.pending = None;
        if self.jobs.send(Job { id, cached, send }).is_err() {
            return false;
        }
        self.pending = Some((id, reply));
        true
    }
    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn cancel(&mut self) {
        self.pending = None;
    }
    pub(super) fn poll(&mut self) -> Option<Reply> {
        let (_, rx) = self.pending.as_ref()?;
        let result = match rx.try_recv() {
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("Preview worker ended".into()),
            Ok(response) => response,
        };
        self.pending = None;
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn only_the_last_selection_can_start() {
        let mut worker = Worker::new().unwrap();
        for i in 0..35 {
            assert!(worker.request(i, None));
        }
        let (_, reply) = worker.pending.as_ref().unwrap();
        let mut prepared = reply.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        assert_eq!(prepared.id, 34);
        assert_eq!(prepared.preview.index, Some(34));
        assert!(prepared.clip.is_some());
        assert!(prepared.chart.is_some());
        assert!(prepared.source.frame > 0);
        let mut restart =
            super::super::Source::from_clip(&prepared.clip.take().unwrap(), vec![]).unwrap();
        let mut direct = super::super::Source::recording(34).unwrap();
        assert_eq!(restart.next().unwrap(), direct.next().unwrap());
        assert!(worker.request(4, None));
        assert!(worker.pending());
        worker.cancel();
        assert!(!worker.pending());
        assert!(worker.poll().is_none());
        assert!(worker.pending.is_none());
    }
}
