//! Semaphore

use crate::sync::UPSafeCell;
use crate::task::{block_current_and_run_next, current_process, current_task, wakeup_task, TaskControlBlock, get_current_tid};
use alloc::{collections::VecDeque, sync::Arc};

/// semaphore structure
pub struct Semaphore {
    /// semaphore inner
    pub inner: UPSafeCell<SemaphoreInner>,
}

pub struct SemaphoreInner {
    pub count: isize,
    pub wait_queue: VecDeque<Arc<TaskControlBlock>>,
}

impl Semaphore {
    /// Create a new semaphore
    pub fn new(res_count: usize) -> Self {
        trace!("kernel: Semaphore::new");
        Self {
            inner: unsafe {
                UPSafeCell::new(SemaphoreInner {
                    count: res_count as isize,
                    wait_queue: VecDeque::new(),
                })
            },
        }
    }

    /// up operation of semaphore
    pub fn up(&self, semaphore_id: usize) {
        trace!("kernel: Semaphore::up");
        let mut inner = self.inner.exclusive_access();
        inner.count += 1;
        let tid = get_current_tid();
        let process = current_process();
        let mut process_inner = process.inner_exclusive_access();
        if process_inner.deadlock.semaphore_allocation[tid][semaphore_id] > 0{     
            process_inner.deadlock.semaphore_allocation[tid][semaphore_id] -= 1;
        }
        if inner.count <= 0 {
            if let Some(task) = inner.wait_queue.pop_front() {
                let new_tid = task.inner_exclusive_access().res.as_ref().unwrap().tid;
                process_inner.deadlock.semaphore_allocation[new_tid][semaphore_id] += 1;
                process_inner.deadlock.semaphore_need[new_tid][semaphore_id] -= 1;
                drop(process_inner);
                drop(process);
                wakeup_task(task);
            }
        }else {
            process_inner.deadlock.semaphore_available[semaphore_id] += 1;
        }
    }

    /// down operation of semaphore
    pub fn down(&self, semaphore_id: usize) -> isize{
        trace!("kernel: Semaphore::down");
        let tid = get_current_tid();
        let process = current_process();
        let mut process_inner = process.inner_exclusive_access();
        process_inner.deadlock.semaphore_need[tid][semaphore_id] += 1;
        if process_inner.deadlock.dead_check && process_inner.deadlock.semaphore_check() {
            process_inner.deadlock.semaphore_need[tid][semaphore_id] -= 1;
            return -0xdead;
        }
        let mut inner = self.inner.exclusive_access();
        inner.count -= 1;
        if inner.count < 0 {
            inner.wait_queue.push_back(current_task().unwrap());
            drop(inner);
            drop(process_inner);
            drop(process);
            block_current_and_run_next();
        }else {
            process_inner.deadlock.semaphore_need[tid][semaphore_id] -= 1;
            process_inner.deadlock.semaphore_available[semaphore_id] -= 1;
            process_inner.deadlock.semaphore_allocation[tid][semaphore_id] += 1;
        }
        0
    }
}
