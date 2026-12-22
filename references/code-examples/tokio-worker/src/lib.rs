use tokio::sync::mpsc;

#[derive(Debug)]
pub struct Job {
    pub id: u64,
    pub payload: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct JobResult {
    pub id: u64,
    pub normalized_payload: String,
}

/// Processes jobs until the bounded input channel is closed.
/// The returned count allows the owner to observe how much work drained.
pub async fn run_worker(
    mut jobs: mpsc::Receiver<Job>,
    results: mpsc::Sender<JobResult>,
) -> usize {
    let mut processed = 0;

    while let Some(job) = jobs.recv().await {
        let result = JobResult {
            id: job.id,
            normalized_payload: job.payload.trim().to_uppercase(),
        };

        // A closed result channel means the consumer is gone; stop rather
        // than continue doing work that cannot be delivered.
        if results.send(result).await.is_err() {
            break;
        }
        processed += 1;
    }

    processed
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{timeout, Duration};

    #[tokio::test]
    async fn bounded_worker_processes_jobs_and_drains_on_close() {
        let (job_tx, job_rx) = mpsc::channel(2);
        let (result_tx, mut result_rx) = mpsc::channel(2);
        let worker = tokio::spawn(run_worker(job_rx, result_tx));

        job_tx.send(Job { id: 10, payload: " hello ".into() }).await.unwrap();
        job_tx.send(Job { id: 11, payload: "rust".into() }).await.unwrap();
        drop(job_tx); // Closing input tells the worker there will be no more jobs.

        let first = timeout(Duration::from_secs(1), result_rx.recv()).await.unwrap().unwrap();
        let second = timeout(Duration::from_secs(1), result_rx.recv()).await.unwrap().unwrap();
        assert_eq!(first, JobResult { id: 10, normalized_payload: "HELLO".into() });
        assert_eq!(second, JobResult { id: 11, normalized_payload: "RUST".into() });
        assert_eq!(timeout(Duration::from_secs(1), worker).await.unwrap().unwrap(), 2);
    }

    #[tokio::test]
    async fn worker_stops_when_result_consumer_is_dropped() {
        let (job_tx, job_rx) = mpsc::channel(1);
        let (result_tx, result_rx) = mpsc::channel(1);
        drop(result_rx);

        let worker = tokio::spawn(run_worker(job_rx, result_tx));
        job_tx.send(Job { id: 1, payload: "work".into() }).await.unwrap();
        drop(job_tx);

        assert_eq!(timeout(Duration::from_secs(1), worker).await.unwrap().unwrap(), 0);
    }
}
