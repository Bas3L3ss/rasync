# rasync

A minimal asynchronous runtime written in Rust, built from scratch to understand async execution, task scheduling, and runtime architecture.

`rasync` is a learning-oriented project inspired by runtimes such as [Tokio](https://tokio.rs/) and [Node.js](https://nodejs.org/). Its purpose is to explore how asynchronous programs execute, how tasks cooperate, how suspended operations resume, and how runtimes interact with the operating system.

The initial goal is to build a functional, single-threaded async runtime in **one week**, prioritizing architectural understanding over production readiness.

## Goals

The primary goal is to understand the internal mechanisms behind asynchronous runtimes by implementing their core components.

Specifically:

- Understand Rust's `Future` execution model and state machines.
- Implement a custom executor that polls futures.
- Understand task scheduling and cooperative concurrency.
- Implement a task system with custom `Waker` support.
- Build a ready queue for scheduling executable tasks.
- Implement asynchronous timers without blocking executor threads.
- Understand how asynchronous operations interact with operating system events.
- Explore the architectural similarities and differences between Tokio and Node.js.

## Non-goals

This project does not aim to become a production-ready alternative to Tokio.

The following features are outside the initial scope:

- Production-grade multi-threaded scheduling.
- Work stealing.
- Complete asynchronous networking support.
- Asynchronous filesystem operations.
- Advanced task cancellation and synchronization.
- Runtime performance optimization.
- Full compatibility with the standard Rust async ecosystem.

These may be explored in future iterations.

## Core Concepts

The project focuses on understanding the following concepts:

| Concept     | Description                                               |
| ----------- | --------------------------------------------------------- |
| `Future`    | Represents an asynchronous computation.                   |
| `Poll`      | Indicates whether a future is pending or completed.       |
| `Waker`     | Notifies the executor that a task should be polled again. |
| Executor    | Drives asynchronous tasks by polling their futures.       |
| Task        | Owns a future and its scheduling state.                   |
| Scheduler   | Determines which tasks should be executed.                |
| Ready Queue | Stores tasks that are ready to be polled.                 |
| Timer       | Tracks deadlines and wakes suspended tasks.               |
| Reactor     | Monitors external events, particularly I/O readiness.     |

## Architecture

The initial runtime follows a single-threaded executor architecture.

```text
                  User Application
                         |
                         v
                   Runtime API
                  /          \
             block_on()     spawn()
                  |            |
                  v            v
               Executor <------+
                  |
                  v
             Ready Queue
                  |
                  v
               Task
                  |
                  v
             Future::poll()
                  |
             +----+----+
             |         |
           Ready     Pending
             |         |
             v         v
         Completed   Waiting
                       |
                       v
                    Waker
                       |
                       v
                  Ready Queue
```

### Runtime

Provides the public interface for interacting with the runtime.

Expected responsibilities:

- Initialize the executor.
- Execute a top-level future.
- Spawn asynchronous tasks.
- Manage runtime components.

### Executor

Responsible for driving asynchronous execution.

Expected responsibilities:

- Receive scheduled tasks.
- Poll task futures.
- Handle completed tasks.
- Wait for new scheduling notifications when no tasks are ready.

### Task

Represents an independently scheduled asynchronous computation.

A task owns its future and provides the mechanism through which the executor can poll it.

Expected responsibilities:

- Store the future.
- Track task execution state.
- Provide a `Waker`.
- Notify the scheduler when execution should resume.

### Scheduler

Manages task scheduling.

The initial implementation uses a ready queue to coordinate which tasks should be polled.

Tasks returning `Poll::Pending` are not continuously polled. They must be scheduled again when an event makes progress possible.

### Timer

Provides asynchronous time-based operations.

Expected behavior:

1. Register a deadline.
2. Store the corresponding task's `Waker`.
3. Allow the executor to continue executing other tasks.
4. Wake the task when its deadline expires.

The timer must not block the executor while waiting.

### Reactor (Exploratory)

A future component responsible for monitoring external events such as socket readiness.

The initial project focuses on understanding the reactor pattern and operating system interfaces such as Linux `epoll`, rather than implementing a complete networking stack.

## Public API

The intended API is:

```rust
use rasync::{Runtime, sleep, yield_now};
use std::time::Duration;

fn main() {
    let runtime = Runtime::new();

    runtime.block_on(async {
        runtime.spawn(async {
            println!("Task A started");

            sleep(Duration::from_secs(3)).await;

            println!("Task A finished");
        });

        runtime.spawn(async {
            for i in 0..5 {
                println!("Task B: {i}");
                yield_now().await;
            }
        });
    });
}
```

This API is a design target and may evolve during implementation.

### Core Features

| Feature        | Description                                            | Priority |
| -------------- | ------------------------------------------------------ | -------- |
| `block_on()`   | Execute a future until completion.                     | Required |
| `spawn()`      | Spawn independent asynchronous tasks.                  | Required |
| Custom `Waker` | Notify the executor when tasks need polling.           | Required |
| Ready Queue    | Manage executable tasks.                               | Required |
| `yield_now()`  | Cooperatively yield execution.                         | Required |
| `sleep()`      | Suspend a task until a deadline.                       | Required |
| Task Lifecycle | Track creation, scheduling, suspension and completion. | Required |
| Panic Handling | Handle task panics without corrupting the executor.    | Basic    |
| Blocking Pool  | Isolate blocking operations.                           | Optional |
| Async TCP      | Explore asynchronous networking.                       | Stretch  |

## Development Roadmap

The initial development target is seven days.

### Day 1 — Future Execution Model

**Objective:** Understand and implement the fundamental Future execution mechanism.

- Study `Future`, `Poll`, `Context` and `Waker`.
- Understand async state machines.
- Implement a minimal `block_on()`.
- Manually poll a future until completion.
- Understand pinning and `Unpin`.

**Deliverable:** A minimal executor capable of running a future to completion.

### Day 2 — Executor and Task Scheduling

**Objective:** Execute multiple futures on a single OS thread.

- Implement the task abstraction.
- Implement a ready queue.
- Implement a custom Waker using `std::task::Wake`.
- Implement the executor polling loop.
- Handle task completion.

**Deliverable:** Multiple asynchronous tasks executing on one OS thread.

### Day 3 — Task Spawning and Cooperative Scheduling

**Objective:** Support independently spawned tasks.

- Implement `spawn()`.
- Implement task lifecycle management.
- Implement `yield_now()`.
- Understand cooperative scheduling.
- Explore task state transitions.

**Deliverable:** Multiple spawned tasks cooperating through the executor.

### Day 4 — Asynchronous Timers

**Objective:** Implement non-blocking time-based operations.

- Understand timer registration and deadlines.
- Store Wakers for suspended tasks.
- Implement a timer service.
- Implement `sleep()`.
- Wake tasks when their deadlines expire.

**Deliverable:** A sleeping task does not prevent other tasks from executing.

### Day 5 — Operating System I/O and Reactors

**Objective:** Understand how asynchronous runtimes interact with operating systems.

- Understand blocking versus non-blocking I/O.
- Study the reactor pattern.
- Explore Linux `epoll`.
- Understand I/O readiness notifications.
- Explore how Tokio uses Mio.
- Understand blocking thread pools.

**Deliverable:** A technical design for integrating asynchronous I/O into `rasync`.

### Day 6 — Tokio and Node.js Architecture

**Objective:** Understand how mature asynchronous runtimes solve similar problems.

Study Tokio:

- Executor and scheduler.
- Multi-threaded runtime.
- Work stealing.
- I/O driver.
- Timer driver.
- Blocking thread pool.

Study Node.js:

- V8 and libuv.
- Event loop.
- Event loop phases.
- Callback queues.
- Microtasks and Promise scheduling.
- `process.nextTick()`.
- Worker threads.

**Deliverable:** Architectural comparison between `rasync`, Tokio and Node.js.

### Day 7 — Integration and Testing

**Objective:** Integrate the components and verify the runtime's behavior.

- Complete the public API.
- Test concurrent task execution.
- Test timer wakeups.
- Test cooperative yielding.
- Test task completion and panic handling.
- Verify that the executor does not busy-spin.
- Document architectural decisions and limitations.

**Deliverable:** A working minimal async runtime and technical documentation.

## Acceptance Criteria

The initial implementation is considered successful when:

- [ ] A future can be executed using `block_on()`.
- [ ] Multiple futures can be scheduled on one OS thread.
- [ ] Tasks can be spawned independently.
- [ ] The executor polls only scheduled tasks.
- [ ] A future can return `Poll::Pending` and resume through a Waker.
- [ ] Tasks can cooperatively yield execution.
- [ ] An asynchronous timer can suspend and resume tasks.
- [ ] A waiting task does not block other ready tasks.
- [ ] Completed tasks are not polled again.
- [ ] A task panic does not silently corrupt the executor.
- [ ] The executor does not busy-spin when no tasks are ready.

## Learning Resources

### Rust Async

- [The Rust Programming Language — Asynchronous Programming](https://doc.rust-lang.org/book/ch17-00-async-await.html)
- [Future Trait](https://doc.rust-lang.org/std/future/trait.Future.html)
- [Waker](https://doc.rust-lang.org/std/task/struct.Waker.html)
- [Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)
- [Asynchronous Programming in Rust (Async Book)](https://rust-lang.github.io/async-book/)

### Tokio

- [Tokio Documentation](https://docs.rs/tokio/latest/tokio/)
- [Tokio Runtime](https://docs.rs/tokio/latest/tokio/runtime/index.html)
- [Tokio Task](https://docs.rs/tokio/latest/tokio/task/index.html)
- [Tokio GitHub Repository](https://github.com/tokio-rs/tokio)

### Node.js

- [Node.js Event Loop](https://nodejs.org/en/learn/asynchronous-work/event-loop-timers-and-nexttick)
- [Don't Block the Event Loop](https://nodejs.org/en/learn/asynchronous-work/dont-block-the-event-loop)
- [libuv Documentation](https://docs.libuv.org/en/v1.x/)

### Operating Systems

- [Linux epoll](https://man7.org/linux/man-pages/man7/epoll.7.html)
- [Linux Non-blocking I/O](https://man7.org/linux/man-pages/man2/fcntl.2.html)

## Design Philosophy

`rasync` is an educational implementation, not an abstraction exercise.

Every component should exist because it solves a specific runtime problem.

Prefer understanding the underlying mechanisms over introducing abstractions prematurely. Keep the implementation small, explicit and testable.

When possible, implement a simplified version first, understand its limitations, and then compare it with the corresponding production implementation in Tokio or Node.js.

**The ultimate objective is to understand how an asynchronous runtime turns suspended computations into executable work, coordinates their execution, and interacts with the operating system to make progress without unnecessarily blocking threads.**
