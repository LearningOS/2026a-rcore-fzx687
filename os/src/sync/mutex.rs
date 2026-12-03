//! Mutex (spin-like and blocking(sleep))

use super::UPSafeCell;
use crate::task::{current_process, TaskControlBlock};
use crate::task::{block_current_and_run_next, suspend_current_and_run_next};
use crate::task::{current_task, wakeup_task, get_current_tid};
use alloc::{collections::VecDeque, sync::Arc};

/// Mutex trait
pub trait Mutex: Sync + Send {
    /// Lock the mutex
    fn lock(&self, mutex_id: usize) -> isize;
    /// Unlock the mutex
    fn unlock(&self, mutex_id: usize);
}

/// Spinlock Mutex struct
pub struct MutexSpin {
    locked: UPSafeCell<bool>,
}

impl MutexSpin {
    /// Create a new spinlock mutex
    pub fn new() -> Self {
        Self {
            locked: unsafe { UPSafeCell::new(false) },
        }
    }
}

impl Mutex for MutexSpin {
    /// Lock the spinlock mutex
    fn lock(&self,mutex_id: usize) -> isize{
        trace!("kernel: MutexSpin::lock");
        let tid = get_current_tid();
        let process = current_process();
        let mut process_inner = process.inner_exclusive_access();
        process_inner.deadlock.mutex_need[tid][mutex_id] += 1;
        if process_inner.deadlock.dead_check && process_inner.deadlock.mutex_check() {
            process_inner.deadlock.mutex_need[tid][mutex_id] -= 1;
            return -0xdead;
        }
        drop(process_inner);
        drop(process);
        loop {
            let mut locked = self.locked.exclusive_access();
            if *locked {
                drop(locked);
                suspend_current_and_run_next();
                continue;
            } else {
                *locked = true;
                let process = current_process();
                let mut process_inner = process.inner_exclusive_access();     
                process_inner.deadlock.mutex_need[tid][mutex_id] -= 1;
                process_inner.deadlock.mutex_allocation[tid][mutex_id] += 1;
                process_inner.deadlock.mutex_available[mutex_id] -= 1;
                return 0;
            }
        }
    }

    fn unlock(&self, mutex_id: usize) {
        trace!("kernel: MutexSpin::unlock");
        let mut locked = self.locked.exclusive_access();
        *locked = false;
        let tid = get_current_tid();
        let process = current_process();
        let mut process_inner = process.inner_exclusive_access();
        process_inner.deadlock.mutex_allocation[tid][mutex_id] -= 1;
        process_inner.deadlock.mutex_available[mutex_id] += 1;
    }
}

/// Blocking Mutex struct
pub struct MutexBlocking {
    inner: UPSafeCell<MutexBlockingInner>,
}

pub struct MutexBlockingInner {
    locked: bool,
    wait_queue: VecDeque<Arc<TaskControlBlock>>,
}

impl MutexBlocking {
    /// Create a new blocking mutex
    pub fn new() -> Self {
        trace!("kernel: MutexBlocking::new");
        Self {
            inner: unsafe {
                UPSafeCell::new(MutexBlockingInner {
                    locked: false,
                    wait_queue: VecDeque::new(),
                })
            },
        }
    }
}

impl Mutex for MutexBlocking {
    /// lock the blocking mutex
    fn lock(&self, mutex_id: usize) -> isize{
        trace!("kernel: MutexBlocking::lock");
        let mut mutex_inner = self.inner.exclusive_access();
        let tid = get_current_tid();
        let process = current_process();
        let mut process_inner = process.inner_exclusive_access();
        process_inner.deadlock.mutex_need[tid][mutex_id] += 1;
        if process_inner.deadlock.dead_check && process_inner.deadlock.mutex_check() {
            process_inner.deadlock.mutex_need[tid][mutex_id] -= 1;
            return -0xdead;
        }
        if mutex_inner.locked {
            mutex_inner.wait_queue.push_back(current_task().unwrap());
            drop(mutex_inner);
            drop(process_inner);
            drop(process);
            block_current_and_run_next();
        } else {
            mutex_inner.locked = true;
            process_inner.deadlock.mutex_need[tid][mutex_id] -= 1;
            process_inner.deadlock.mutex_allocation[tid][mutex_id] += 1;
            process_inner.deadlock.mutex_available[mutex_id] -= 1;
        }
        0
    }

    /// unlock the blocking mutex
    fn unlock(&self, mutex_id: usize) {
        trace!("kernel: MutexBlocking::unlock");
        let mut mutex_inner = self.inner.exclusive_access();
        assert!(mutex_inner.locked);
        let current_tid = get_current_tid();
        let process = current_process();
        let mut process_inner = process.inner_exclusive_access();
        process_inner.deadlock.mutex_allocation[current_tid][mutex_id] -= 1;
        if let Some(waking_task) = mutex_inner.wait_queue.pop_front() {
            let tid = waking_task.inner_exclusive_access().res.as_ref().unwrap().tid;
            process_inner.deadlock.mutex_need[tid][mutex_id] -= 1;
            process_inner.deadlock.mutex_allocation[tid][mutex_id] += 1;
            wakeup_task(waking_task);
        } else {
            mutex_inner.locked = false;
            process_inner.deadlock.mutex_available[mutex_id] += 1;
        }
    }
}
