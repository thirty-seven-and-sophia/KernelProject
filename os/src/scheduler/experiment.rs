//! In-memory counters for two workers in the accounting comparison.

#[derive(Clone, Copy)]
pub(crate) struct Demotion {
    pub(crate) cpu: usize,
    pub(crate) yields: usize,
    pub(crate) order: usize,
}

#[derive(Default)]
pub(crate) struct AccountingRun {
    pub(crate) cpu: usize,
    pub(crate) yields: usize,
    pub(crate) demotions: [Option<Demotion>; 2],
    pub(crate) finished: bool,
}

pub(super) struct AccountingExperiment {
    pub(super) owner: usize,
    pub(super) runs: [AccountingRun; 2],
    next_demotion: usize,
}

impl AccountingExperiment {
    pub(super) fn new(owner: usize) -> Self {
        Self {
            owner,
            runs: Default::default(),
            next_demotion: 1,
        }
    }

    pub(super) fn record_demotion(&mut self, slot: usize, level: usize) {
        let run = &mut self.runs[slot];
        run.demotions[level] = Some(Demotion {
            cpu: run.cpu,
            yields: run.yields,
            order: self.next_demotion,
        });
        self.next_demotion += 1;
    }
}
