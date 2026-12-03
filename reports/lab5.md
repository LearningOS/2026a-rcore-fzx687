# Lab5 实验Report
## 实现的功能
1. 在 `./os/src/sync` 中添加了 `deadlock_detector.rs` 文件，实现了 `Deadlock` 结构体。该结构体中分离了 mutex 和 semaphore 的死锁检测，所以使用六个 Vec :`mutex_available`(剩余的命名规则与这一致)。此外，为结构体实现了 `new`, `mutex_check`, `semaphore_check`, `enlarge_mutex`, `enlarge_semaphore`等方法。
2. 在 `ProcessControlBlockInner` 中添加了 `deadlock: Deadlock`。
3. 为 `mutex` 和 `semaphore` 的各种方法添加 deadlock 相关的维护和死锁的判定。
4. 在 `mutex`, `semaphore` 和 `thread` 创建的时候扩容 deadlock。
## 问答
1.  + 需要回收的资源有：tid, fd_table, TCB, 各种同步资源（mutex_list, semaphore_list, convador_list,以及我新添加的 deadlock）,各个线程的用户栈、内核栈 ,地址空间, PCB, pid.
    + 其他线程的 TCB 可能被引用的地方： ProcessControlBlockInner.tasks, MANAGER.ready_queue, timer 中的tasks (上面这三个需要主动回收), mutex, semaphore, convador(这三个会随着 PCB 自动回收)
2.  + mutex_1 是抢占式获得锁，而 mutex_2 是直接移交锁。
    + mutex_1 的实现是抢占式，公平性不如 mutex_2 的 FIFO，可能会导致某个线程一直无法获得锁。此外，重复的尝试获得锁也会带来额外的开销。
    + mutex_2 的调度方式需要求。如果被唤醒的线程迟迟没有调度，其他本来能够正常运行的线程也会因为无法获得锁而阻塞。
## 荣誉准则
1. 在完成本次实验的过程（含此前学习的过程）中，我曾分别与 以下各位 就（与本次实验相关的）以下方面做过交流，还在代码中对应的位置以注释形式记录了具体的交流对象及内容：无
2. 此外，我也参考了 以下资料 ，还在代码中对应的位置以注释形式记录了具体的参考来源及内容：无
3.  我独立完成了本次实验除以上方面之外的所有工作，包括代码与文档。 我清楚地知道，从以上方面获得的信息在一定程度上降低了实验难度，可能会影响起评分。
4. 我从未使用过他人的代码，不管是原封不动地复制，还是经过了某些等价转换。 我未曾也不会向他人（含此后各届同学）复制或公开我的实验代码，我有义务妥善保管好它们。 我提交至本实验的评测系统的代码，均无意于破坏或妨碍任何计算机系统的正常运转。 我清楚地知道，以上情况均为本课程纪律所禁止，若违反，对应的实验成绩将按“-100”分计。