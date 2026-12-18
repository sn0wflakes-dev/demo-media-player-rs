use std::sync::Arc;

use tokio::{
    sync::broadcast::{Receiver, Sender, channel, error::RecvError},
    task::JoinHandle,
};

use tracing::error;

use crate::core::event::Event;

pub trait Observer: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    fn on_event(&self, event: &Event);
}

#[derive(Debug)]
pub struct EventBus {
    tx: Sender<Arc<Event>>,
}

impl EventBus {
    pub fn new(cap: usize) -> Self {
        let (tx, _) = channel(cap);
        Self { tx }
    }

    pub fn publish(&self, event: Event) {
        let _ = self.tx.send(Arc::new(event));
    }

    pub fn subscribe_raw(&self) -> Receiver<Arc<Event>> {
        self.tx.subscribe()
    }

    pub fn subscribe(&self, observer: Arc<dyn Observer>) -> JoinHandle<()> {
        let mut rx = self.tx.subscribe();

        tokio::spawn(async move {
            loop {
                match rx.recv().await {
                    Ok(event) => observer.on_event(&event),
                    Err(RecvError::Lagged(n)) => {
                        error!("[event-bus] {} missed {n} event", observer.name());
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        })
    }
}
