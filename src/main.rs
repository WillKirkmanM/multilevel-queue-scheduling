use std::collections::VecDeque;
use std::cmp::min;

/// Represents a single process in the scheduler.
#[derive(Debug, Clone)]
struct Process {
    id: u32,
    burst_time: u32,
    remaining_time: u32,
}

impl Process {
    fn new(id: u32, burst_time: u32) -> Self {
        Process {
            id,
            burst_time,
            remaining_time: burst_time,
        }
    }
}

/// The Multi-Level Queue Scheduler.
struct Scheduler {
    queues: Vec<VecDeque<Process>>,
    quantums: Vec<u32>, // Time quantum per queue. A quantum of 0 represents FCFS.
}

impl Scheduler {
    /// Creates a new scheduler with a specific number of levels and their respective time quantums.
    fn new(levels: usize, quantums: Vec<u32>) -> Self {
        assert_eq!(levels, quantums.len(), "Must provide a quantum for each queue level");
        
        let mut queues = Vec::with_capacity(levels);
        for _ in 0..levels {
            queues.push(VecDeque::new());
        }
        
        Scheduler { queues, quantums }
    }

    /// Adds a process to a specific priority queue level.
    /// Level 0 is the highest priority.
    fn add_process(&mut self, level: usize, process: Process) {
        if level < self.queues.len() {
            self.queues[level].push_back(process.clone());
            println!("Added Process P{} to Queue {}", process.id, level);
        } else {
            eprintln!("Error: Queue level {} does not exist.", level);
        }
    }

    /// Runs the scheduling simulation until all queues are empty.
    fn run(&mut self) {
        let mut current_time = 0;

        println!("\n--- Starting Multi-Level Queue Scheduling ---");

        loop {
            let mut is_idle = true;

            // Iterate through queues based on priority (0 is highest)
            for level in 0..self.queues.len() {
                if !self.queues[level].is_empty() {
                    is_idle = false;
                    
                    // Pop the process from the front of the queue
                    let mut process = self.queues[level].pop_front().unwrap();
                    let quantum = self.quantums[level];

                    let execute_time = if quantum == 0 {
                        // FCFS: Execute until completion
                        process.remaining_time
                    } else {
                        // Round Robin: Execute for the quantum or remaining time, whichever is smaller
                        min(quantum, process.remaining_time)
                    };

                    println!(
                        "[Time {}] Executing Process P{} from Queue {} for {} units",
                        current_time, process.id, level, execute_time
                    );

                    current_time += execute_time;
                    process.remaining_time -= execute_time;

                    if process.remaining_time > 0 {
                        // If the process isn't finished, put it back at the end of the SAME queue
                        println!("          -> Process P{} preempted. Remaining time: {}", process.id, process.remaining_time);
                        self.queues[level].push_back(process);
                    } else {
                        println!("          -> Process P{} COMPLETED at time {}", process.id, current_time);
                    }

                    // Break the loop to re-evaluate from the highest priority queue.
                    // This ensures strict priority between queues.
                    break;
                }
            }

            // If we looped through all queues and found no processes, we are done.
            if is_idle {
                println!("--- All queues empty. Scheduling complete at Time {} ---", current_time);
                break;
            }
        }
    }
}

fn main() {
    // Define 3 queues: Level 0 (RR, q=2), Level 1 (RR, q=4), Level 2 (FCFS, q=0)
    let quantums = vec![2, 4, 0];
    let mut scheduler = Scheduler::new(3, quantums);

    // Add processes to different queues
    // Higher priority queue (Level 0)
    scheduler.add_process(0, Process::new(1, 5));
    scheduler.add_process(0, Process::new(2, 3));
    
    // Medium priority queue (Level 1)
    scheduler.add_process(1, Process::new(3, 8));
    
    // Lowest priority queue (Level 2)
    scheduler.add_process(2, Process::new(4, 10));

    // Run the simulation
    scheduler.run();
}