# Company Brain Desktop

Desktop client for **Company Brain — Ember Island IT Services**, built with Rust and [`eframe`/`egui`](https://github.com/emilk/egui).

## Features

- **Laptop Lookup** — Search devices by ID to view hardware specs, status, assigned customer, and linked support tickets.
- **Customers** — Filter and browse customer accounts with a master-detail view of support agreements (PDF), assigned laptops, and ticket history.
- **Support Guides** — Search and read Markdown-rendered internal IT procedures and troubleshooting guides.
- **Ask AI** — Query the Company Brain RAG assistant (`/api/ask`) with Markdown answers and direct links to source records and PDFs.
- **Dark & Light Themes** — Switch themes from the top navigation bar and monitor live API health status.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain, 2021 edition)
- On Windows: Visual Studio Build Tools with the **Desktop development with C++** workload

## Getting Started

Run in development mode:

```bash
cargo run
```

Build a release binary:

```bash
cargo build --release
```

Run a compile check:

```bash
cargo check
```

## Configuration

The backend API endpoint is configured via `API_BASE` in `src/main.rs`.
