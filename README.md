# rasync

A minimal asynchronous runtime written from scratch in Rust to explore async execution, task scheduling, timers, and runtime architecture.

`rasync` is a learning-oriented project inspired by runtimes such as [Tokio](https://tokio.rs/) and [Node.js](https://nodejs.org/). Its purpose is to understand how asynchronous programs execute, how suspended tasks resume, and how a runtime coordinates work.

## Current status

`rasync` currently has a working minimal async runtime with:

- A custom executor that polls asynchronous tasks.
- Task spawning through a runtime handle.
- A ready-task queue used to schedule tasks for polling.
- Custom task `Waker` support.
- `block_on()` for driving a top-level future to completion.
- `yield_now()` for cooperative task scheduling.
- Asynchronous `sleep()` backed by a timer service.
- A dedicated timer thread that tracks deadlines and wakes sleeping tasks.
- Timer shutdown when `block_on()` finishes.

The executor polls tasks on the thread calling `block_on()`. The timer runs on a separate operating-system thread. Sleeping tasks therefore do not block the executor from polling other ready tasks.

`block_on()` consumes the `Runtime`, so a runtime instance is intended to be used for one top-level execution.

## Goals

The project is primarily intended to develop a practical understanding of:

- Rust's `Future`, `Poll`, `Context`, and `Waker` model.
- How `async` functions are represented as state machines.
- Pinning and the requirements of polling futures.
- Task ownership, scheduling, and lifecycle.
- Cooperative concurrency on a single executor thread.
- Timer registration, deadline tracking, and task wakeups.
- The boundary between an async runtime and operating-system facilities.
- The architectural similarities and differences between Tokio and Node.js.

## Non-goals

`rasync` is an educational implementation, not a production-ready alternative to Tokio.

It does not currently aim to provide:

- A multi-threaded task executor or work stealing.
- Asynchronous networking or a complete I/O reactor.
- Asynchronous filesystem operations.
- A blocking thread pool.
- Full compatibility with the standard Rust async ecosystem.
- Production-grade cancellation, error handling, or performance.

These are possible areas for later exploration, not promises about the project's scope.

## Architecture

The runtime currently has three main pieces:

```text
                 User application
                        |
                        v
                     Runtime
                  /     |      \
                 /      |       \
                v       v        v
           Executor  Runtime   Timer
                      Handle   thread
              |         |         |
              v         |         v
          Ready queue   |    Deadline heap
              |         |         |
              v         |         v
             Task <-----+      Waker
              |
              v
         Future::poll()
           /       \
        Ready     Pending
          |          |
          v          v
      Completed   Suspended
                     |
                     v
              Waker schedules
               task for poll
```

### Runtime

Owns and coordinates the runtime components:

- Creates the executor and timer.
- Provides a handle for spawning tasks.
- Drives a top-level future through `block_on()`.
- Starts and shuts down the timer worker as part of `block_on()`.

`block_on()` consumes the runtime. The current lifecycle is intentionally one-shot.

### Executor

Drives asynchronous execution:

- Receives scheduled tasks.
- Polls task futures.
- Handles tasks that complete.
- Waits for more scheduled work when the ready queue is empty.

The executor itself runs on the thread that calls `block_on()`. It does not continuously poll tasks that returned `Poll::Pending`; those tasks must be woken and scheduled again.

### Task and scheduling

A task owns an asynchronous computation and provides the scheduling mechanism used by its `Waker`.

When a future returns `Poll::Pending`, its task is not discarded. It remains suspended until an event wakes it. The Waker schedules the task so the executor can poll it again.

The runtime handle allows code running inside the runtime to spawn additional tasks.

### Timer

The timer provides asynchronous deadline-based waiting:

1. A sleeping future registers its deadline and Waker.
2. The timer stores the entry in a deadline-ordered heap.
3. The executor remains free to poll other ready tasks.
4. The timer worker waits until the next deadline or until the timer state changes.
5. When a deadline expires, the timer removes the entry and wakes its task.

The timer worker does not poll or execute futures. It only wakes tasks; the executor remains responsible for polling them.

### Reactor and I/O

There is no I/O reactor yet. A reactor would monitor operating-system events such as socket readiness and wake tasks when those events occur.

Linux `epoll` and the way Tokio uses Mio are useful topics when exploring this part of runtime architecture.

## API example

The following illustrates the current runtime model. The timer is obtained from the runtime and shared with sleeping futures.

```rust
use std::{ sync::Arc, time::Duration };

use rasync::{ runtime::{ Runtime, sleep, yield_now }, wait };

fn main() {
    let rt = Runtime::new();

    let handle = Arc::new(rt.handle());

    let timer_cloned = rt.timer().clone();

    rt.block_on(async move {
        sleep(Duration::from_secs(1), timer_cloned.clone()).await;

        let timer_clone = timer_cloned.clone();
        let t1 = handle.spawn(async move {
            println!("Start expensive");

            wait(Duration::from_secs(3));
            println!("Done expensive 1");

            yield_now().await;

            sleep(Duration::from_secs(1), timer_clone.clone()).await;
            println!("Done async expensive 2");
            sleep(Duration::from_secs(1), timer_clone.clone()).await;

            println!("End expensive");
        });

        let timer_clone2 = timer_cloned.clone();

        let t2 = handle.spawn(async move {
            println!("Start cheap");

            sleep(Duration::from_millis(1), timer_clone2.clone()).await;

            println!("End cheap");
        });

        t1.await;
        t2.await;
    });
}

```

The exact public API may evolve as the runtime's ownership and ergonomics are refined.

## Current capabilities

| Component       | Current role                                             |
| --------------- | -------------------------------------------------------- |
| `Runtime`       | Owns the executor and timer; drives the top-level future |
| `RuntimeHandle` | Allows tasks to spawn other tasks                        |
| `Executor`      | Polls scheduled tasks on the `block_on()` thread         |
| `Task`          | Owns a future and its scheduling state                   |
| `Waker`         | Schedules a task to be polled again                      |
| Ready queue     | Holds tasks ready for polling                            |
| `yield_now()`   | Yields so other ready tasks can run                      |
| `sleep()`       | Suspends a task until its deadline                       |
| Timer worker    | Tracks deadlines and wakes sleeping tasks                |

## Design philosophy

`rasync` is an educational implementation, not an abstraction exercise.

Every component should exist because it solves a specific runtime problem. Prefer understanding the underlying mechanisms over introducing abstractions prematurely. Keep the implementation small, explicit, and testable.

When possible, implement a simplified version first, understand its limitations, and then compare it with the corresponding production implementation in Tokio or Node.js.

The central question behind the project is:

> How does an asynchronous runtime turn suspended computations into executable work, coordinate their execution, and interact with the operating system without unnecessarily blocking threads?

## Learning resources

### Rust async

- [The Rust Programming Language — Asynchronous Programming](https://doc.rust-lang.org/book/ch17-00-async-await.html)
- [Future trait](https://doc.rust-lang.org/std/future/trait.Future.html)
- [Waker](https://doc.rust-lang.org/std/task/struct.Waker.html)
- [Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)
- [Asynchronous Programming in Rust (Async Book)](https://rust-lang.github.io/async-book/)

### Tokio

- [Tokio documentation](https://docs.rs/tokio/latest/tokio/)
- [Tokio runtime](https://docs.rs/tokio/latest/tokio/runtime/index.html)
- [Tokio task](https://docs.rs/tokio/latest/tokio/task/index.html)
- [Tokio repository](https://github.com/tokio-rs/tokio)

### Node.js

- [Node.js event loop](https://nodejs.org/en/learn/asynchronous-work/event-loop-timers-and-nexttick)
- [Don't block the event loop](https://nodejs.org/en/learn/asynchronous-work/dont-block-the-event-loop)
- [libuv documentation](https://docs.libuv.org/en/v1.x/)

### Operating systems

- [Linux epoll](https://man7.org/linux/man-pages/man7/epoll.7.html)
- [Linux non-blocking I/O](https://man7.org/linux/man-pages/man2/fcntl.2.html)
