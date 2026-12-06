use super::{DatabaseError, LocalDatabase, SqlStatement};
use crate::storage::StorageError;
use futures::{
    channel::mpsc::{unbounded, UnboundedReceiver, UnboundedSender},
    StreamExt,
};
use std::{cell::Cell, rc::Rc};

/// The sending side of the ordered queue of local writes: repositories enqueue the SQL of each
/// change, and a [`WriteQueueReceiver`] applies them to the local database, one batch at a time.
#[derive(Clone, Debug)]
pub struct WriteQueue {
    sender: UnboundedSender<Vec<SqlStatement>>,
    in_flight: Rc<Cell<usize>>,
}

/// The applying side of a [`WriteQueue`].
#[derive(Debug)]
pub struct WriteQueueReceiver {
    receiver: UnboundedReceiver<Vec<SqlStatement>>,
    in_flight: Rc<Cell<usize>>,
}

/// Creates a connected [`WriteQueue`] and [`WriteQueueReceiver`].
pub fn write_queue() -> (WriteQueue, WriteQueueReceiver) {
    let (sender, receiver) = unbounded();
    let in_flight = Rc::new(Cell::new(0));
    (
        WriteQueue {
            sender,
            in_flight: Rc::clone(&in_flight),
        },
        WriteQueueReceiver {
            receiver,
            in_flight,
        },
    )
}

impl WriteQueue {
    /// Queues `statements`, to be applied together in one transaction after every earlier batch.
    ///
    /// Returns [`StorageError::Unavailable`] when the receiving side is gone.
    pub fn enqueue(&self, statements: Vec<SqlStatement>) -> Result<(), StorageError> {
        self.sender
            .unbounded_send(statements)
            .map_err(|_| StorageError::Unavailable)?;
        self.in_flight.set(self.in_flight.get() + 1);
        Ok(())
    }

    /// Returns whether every queued batch has been applied (successfully or not).
    pub fn is_idle(&self) -> bool {
        self.in_flight.get() == 0
    }
}

impl WriteQueueReceiver {
    /// Applies batches as they arrive, until every [`WriteQueue`] is dropped. A failed batch is
    /// reported to `on_failure` and skipped, so later changes still apply. `on_idle` is called
    /// each time the last queued batch has been applied.
    pub async fn run(
        mut self,
        database: &impl LocalDatabase,
        mut on_failure: impl FnMut(DatabaseError),
        mut on_idle: impl FnMut(),
    ) {
        while let Some(batch) = self.receiver.next().await {
            if let Err(error) = self.apply(database, &batch).await {
                on_failure(error);
            }
            if self.in_flight.get() == 0 {
                on_idle();
            }
        }
    }

    /// Applies the batches already queued, in order, and returns how many there were.
    ///
    /// Returns the first [`DatabaseError`]; the failed batch is dropped.
    #[cfg(test)]
    pub async fn apply_queued(
        &mut self,
        database: &impl LocalDatabase,
    ) -> Result<usize, DatabaseError> {
        let mut applied = 0;
        while let Ok(batch) = self.receiver.try_recv() {
            self.apply(database, &batch).await?;
            applied += 1;
        }
        Ok(applied)
    }

    async fn apply(
        &self,
        database: &impl LocalDatabase,
        batch: &[SqlStatement],
    ) -> Result<(), DatabaseError> {
        let outcome = database.execute_batch(batch).await;
        self.in_flight.set(self.in_flight.get().saturating_sub(1));
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct RecordingDatabase {
        batches: RefCell<Vec<Vec<&'static str>>>,
        refuse: bool,
    }

    impl LocalDatabase for RecordingDatabase {
        async fn execute_batch(&self, statements: &[SqlStatement]) -> Result<(), DatabaseError> {
            if self.refuse {
                return Err(DatabaseError::Rejected {
                    reason: "no".to_owned(),
                });
            }
            self.batches
                .borrow_mut()
                .push(statements.iter().map(|statement| statement.sql).collect());
            Ok(())
        }

        async fn query_json(&self, _query: &SqlStatement) -> Result<String, DatabaseError> {
            Ok("[]".to_owned())
        }
    }

    fn statement(sql: &'static str) -> SqlStatement {
        SqlStatement::new(sql, Vec::new())
    }

    #[test]
    fn applies_batches_in_order_and_tracks_what_is_in_flight() {
        let (queue, mut receiver) = write_queue();
        let database = RecordingDatabase::default();
        assert!(queue.is_idle());

        queue
            .enqueue(vec![statement("A1"), statement("A2")])
            .expect("queued");
        queue.enqueue(vec![statement("B")]).expect("queued");
        assert!(!queue.is_idle());

        let applied = futures::executor::block_on(receiver.apply_queued(&database));
        assert_eq!(applied, Ok(2));
        assert!(queue.is_idle());
        assert_eq!(
            *database.batches.borrow(),
            vec![vec!["A1", "A2"], vec!["B"]]
        );
    }

    #[test]
    fn reports_failures_and_keeps_going() {
        let (queue, receiver) = write_queue();
        let database = RecordingDatabase {
            refuse: true,
            ..RecordingDatabase::default()
        };
        queue.enqueue(vec![statement("A")]).expect("queued");
        queue.enqueue(vec![statement("B")]).expect("queued");
        drop(queue);

        let mut failures = Vec::new();
        let mut idle_count = 0;
        futures::executor::block_on(receiver.run(
            &database,
            |error| failures.push(error),
            || idle_count += 1,
        ));
        assert_eq!(failures.len(), 2);
        assert_eq!(idle_count, 1, "idle once, after the last batch");
    }

    #[test]
    fn refuses_writes_once_the_receiver_is_gone() {
        let (queue, receiver) = write_queue();
        drop(receiver);
        assert_eq!(
            queue.enqueue(vec![statement("A")]),
            Err(StorageError::Unavailable)
        );
    }
}
