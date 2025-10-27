use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::anyhow;
use uuid::Uuid;

use crate::query::db::DbConnectionSettings;
use crate::query::worker::{WorkerAck, WorkerHandle, WorkerMessage, WorkerStatus};

#[derive(Clone)]
pub struct Manager {
    workers: Arc<Mutex<HashMap<Uuid, WorkerHandle>>>,
    statuses: Arc<Mutex<HashMap<Uuid, WorkerStatus>>>,
    time_limit: Arc<Mutex<Option<Duration>>>,
}

impl Manager {
    pub fn new() -> Self {
        let workers: Arc<Mutex<HashMap<Uuid, WorkerHandle>>> = Arc::new(Mutex::new(HashMap::new()));
        let statuses: Arc<Mutex<HashMap<Uuid, WorkerStatus>>> = Arc::new(Mutex::new(HashMap::new()));
        let time_limit = Arc::new(Mutex::new(Some(Duration::from_secs(900)))); // default 15 min

        // let workers_clone = Arc::clone(&workers);
        // let statuses_clone = Arc::clone(&statuses);
        // let time_limit_clone = Arc::clone(&time_limit);
        // start_background_thread(workers_clone, statuses_clone, time_limit_clone);

        Self {
            workers,
            statuses,
            time_limit,
        }
    }

    pub fn spawn_worker(&mut self, settings: DbConnectionSettings) -> Uuid {
        let id= Uuid::new_v4();

        // Pass DbConnectionSettings to spawn
        let settings_clone = settings.clone();
        let worker = WorkerHandle::spawn(id, settings);
        self.workers.lock().unwrap().insert(id, worker);

        // Just to log worker data
        // let limit_msg = self
        //     .time_limit
        //     .lock()
        //     .unwrap()
        //     .map(|d| format!("{}s", d.as_secs()))
        //     .unwrap_or_else(|| "off".to_string());

        let name = settings_clone.name;
        println!("[Manager] Spawned worker {id} of type '{name}' (limit: n/a)");
        id
    }

    pub fn set_time_limit(&mut self, secs: Option<u64>) {
        // Maybe
        let mut tl = self.time_limit.lock().unwrap();
        *tl = secs.map(Duration::from_secs);

        match secs {
            Some(s) => println!("[Manager] Time limit set to {s} seconds."),
            None => println!("[Manager] Time limit disabled."),
        }
    }

    pub fn stop_all(&mut self) {
        let ids: Vec<Uuid> = self.workers.lock().unwrap().keys().cloned().collect();
        for id in ids {
            self.stop_worker(id);
        }
    }

    pub fn list_workers(&self) {
        println!("[Manager] Listing workers:");
        let workers = self.workers.lock().unwrap();
        for (id, worker) in workers.iter() {
            if worker.tx.send(WorkerMessage::Status).is_ok() {
                if let Ok(ack) = worker.status_rx.recv_timeout(Duration::from_secs(2)) {
                    println!(
                    "[Manager] Worker {} | Alive: {} | Idle: {} | Last activity: {} | Uptime: {}",
                    ack.id,
                    ack.alive,
                    ack.idle,
                    ack.last_activity,
                    ack.uptime
                );
                } else {
                    println!("[Manager] No ack received from worker {id}");
                }
            } else {
                println!("[Manager] Failed to send status request to worker {id}");
            }
        }
    }

    pub fn send_message(&self, worker_id: Uuid, msg: String) -> Result<WorkerAck, anyhow::Error> {
        let workers = self.workers.lock().unwrap();
        if let Some(worker) = workers.get(&worker_id) {
            if worker.tx.send(WorkerMessage::Log(msg.clone())).is_ok() {
                if let Ok(ack) = worker.ack_rx.recv_timeout(Duration::from_secs(2)) {
                    println!("[Manager] Ack from worker {}: {:?}", worker_id, ack);
                    return Ok(ack);
                } else {
                    println!("[Manager] No ack received from worker {worker_id}");
                    return Err(anyhow!("No ack received"));
                }
            } else {
                return Err(anyhow!("No ack received"));
            }
        } else {
            println!("[Manager] Worker {worker_id} not found");
            return Err(anyhow!("No ack received"));
        }
    }

    pub fn stop_worker(&mut self, worker_id: Uuid) {
        let mut workers = self.workers.lock().unwrap();
        if let Some(worker) = workers.remove(&worker_id) {
            let _ = worker.tx.send(WorkerMessage::Stop);
            if let Ok(ack) = worker.ack_rx.recv_timeout(Duration::from_secs(2)) {
                println!("[Manager] Ack from worker {}: {:?}", worker_id, ack);
            }
            let _ = worker.handle.join();
            self.statuses.lock().unwrap().remove(&worker_id);
            println!("[Manager] Worker {worker_id} stopped");
        } else {
            println!("[Manager] Worker {worker_id} not found");
        }
    }
}

// fn start_background_thread(workers_clone: Arc<Mutex<HashMap<Uuid, WorkerHandle>>>, statuses_clone: Arc<Mutex<HashMap<Uuid, WorkerStatus>>>, time_limit_clone: Arc<Mutex<Option<Duration>>>) {
//     // Checks statuses every 5 seconds
//     // Stops workers exceeding time limit

//     thread::spawn(move || {
//         loop {
//             thread::sleep(Duration::from_secs(5));
//             let mut statuses_guard = statuses_clone.lock().unwrap();
//             let mut workers_guard = workers_clone.lock().unwrap();
//             let limit = *time_limit_clone.lock().unwrap();

//             let mut to_stop = Vec::new();

//             for (id, worker) in workers_guard.iter() {
//                 if let Some(status) = worker.get_status() {
//                     // Check time limit
//                     if let Some(limit) = limit {
//                         if status.alive && parse_uptime_secs(&status.uptime) > limit.as_secs() {
//                             println!("[Manager] Worker {} exceeded time limit, stopping.", id);
//                             let _ = worker.tx.send(WorkerMessage::Stop);
//                             to_stop.push(*id);
//                         }
//                     }
//                     statuses_guard.insert(*id, status);
//                 }
//             }

//             // Cleanup stopped workers
//             for id in to_stop {
//                 if let Some(worker) = workers_guard.remove(&id) {
//                     let _ = worker.handle.join();
//                     statuses_guard.remove(&id);
//                 }
//             }
//         }
//     });
// }

// Parse uptime string back into seconds for comparison
// fn parse_uptime_secs(uptime: &str) -> u64 {
//     let parts: Vec<&str> = uptime.split_whitespace().collect();
//     if parts.len() != 6 {
//         return 0;
//     }
//     let h = parts[0].trim_end_matches('h').parse::<u64>().unwrap_or(0);
//     let m = parts[1].trim_end_matches('m').parse::<u64>().unwrap_or(0);
//     let s = parts[2].trim_end_matches('s').parse::<u64>().unwrap_or(0);
//     h * 3600 + m * 60 + s
// }
