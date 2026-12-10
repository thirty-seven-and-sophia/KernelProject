use super::event::Event;

pub(super) const MAX_CAPACITY: usize = 8192;

pub(super) struct Capture {
    pub(super) owner: usize,
    pub(super) session: usize,
    pub(super) start: usize,
    pub(super) end: Option<usize>,
    pub(super) capacity: usize,
    pub(super) first: usize,
    pub(super) stored: usize,
    pub(super) dropped: usize,
}

pub(super) struct Buffer {
    events: [Event; MAX_CAPACITY],
    pub(super) capture: Option<Capture>,
    next_seq: usize,
    next_session: usize,
}

impl Buffer {
    pub(super) const fn new() -> Self {
        Self {
            events: [Event::EMPTY; MAX_CAPACITY],
            capture: None,
            next_seq: 1,
            next_session: 1,
        }
    }

    pub(super) fn begin(&mut self, owner: usize, capacity: usize, now: usize) -> Option<usize> {
        if self.capture.is_some() || capacity > MAX_CAPACITY {
            return None;
        }
        let session = self.next_session;
        self.next_session = session.checked_add(1)?;
        self.capture = Some(Capture {
            owner,
            session,
            start: now,
            end: None,
            capacity,
            first: self.next_seq,
            stored: 0,
            dropped: 0,
        });
        Some(session)
    }

    pub(super) fn record(&mut self, session: usize, mut event: Event) {
        let Some(capture) = self.capture.as_mut() else {
            return;
        };
        if capture.session != session || capture.capacity == 0 || capture.end.is_some() {
            return;
        }
        event.seq = self.next_seq;
        self.next_seq = self
            .next_seq
            .checked_add(1)
            .expect("trace sequence exhausted");
        if capture.stored < capture.capacity {
            self.events[capture.stored] = event;
            capture.stored += 1;
        } else {
            capture.dropped += 1;
        }
    }

    pub(super) fn events(&self, capture: &Capture) -> &[Event] {
        &self.events[..capture.stored]
    }
}
