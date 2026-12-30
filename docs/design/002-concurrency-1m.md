# 002 — Concurrency: one million requests at once
Status: design (target roadmap phase 5). Not in v0.1 code.

## Goal (user, Dec 30 2026)
The language itself must handle ~1,000,000 simultaneous requests/connections easily, with low memory and CPU,
without the programmer managing threads.

## Model (one way to do it)
- `spawn { ... }` starts a *task*: a green thread, not an OS thread. Start cost ~2 KB stack that grows on demand.
- M:N scheduler: N tasks on as many OS threads as CPU cores, work-stealing (like Go).
- All I/O is non-blocking under the hood: epoll (Linux/Android), kqueue (macOS/iOS), IOCP (Windows),
  io_uring when available. Code still reads top-to-bottom; a task waiting on the network costs no CPU.
- Communication by channels (`ch.send(x)`, `x = ch.receive()`) and actors; no shared mutable state across tasks
  (the compiler checks Send, like Rust), so no data races.
- No GC: each task owns its memory and frees it when it ends; per-request arenas make allocation ~free.
- Fault isolation (spec §6.5): a crashing task/module is stopped by its supervisor, others keep running.
- Back-pressure and limits built in: bounded channels, per-connection timeouts, max-task caps.

## Budget for 1M connections (one machine)
~2–4 KB per idle task + socket buffers → roughly 4–8 GB RAM for 1M idle connections; CPU depends on work per request.
OS must allow it (file-descriptor limits, ephemeral ports). Real-world reference: Go, Erlang and Rust/tokio servers
reach 1M connections on one large machine; Grass aims for the same class.

## Honest limits
The language makes it easy and cheap; final numbers still depend on hardware, network, OS tuning and what each request does.
Beyond one machine, scaling is architecture (load balancers, many nodes).

## Example (planned syntax)
    on http.request (req) {          // each request runs in its own task automatically
        user = db.find(req.query('id')) else {
            req.reply(404, 'not found')
            return
        }
        req.reply(200, '{user.name}')
    }
