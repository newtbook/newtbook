---
title: Code Blocks & Syntax Highlighting
tags:
  - code
  - rust
  - typescript
  - python
created: 2026-10-17 16:29
updated: 2026-10-17 21:34
---

# Code Blocks & Syntax Highlighting

Newtbook provides first-class syntax coloring for code blocks, styled to match the dark theme with monospaced typography, distinct keywords, numbers, strings, and operators.

---

## 1. Rust Code Block

```rust
use axum::{routing::get, Router};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "Hello from Newtbook!" }));
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Listening on http://{}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}
```

---

## 2. TypeScript / Svelte Code Block

```typescript
import { onMount } from 'svelte';
import type { ResolvedNotebook } from './types';

export let activeNotebook: ResolvedNotebook | null = null;

onMount(async () => {
  console.log(`Loaded notebook: ${activeNotebook?.name}`);
});
```

---

## 3. Python Code Block

```python
import os
import yaml

def inspect_vault(vault_path: str):
    config_file = os.path.join(vault_path, ".newtbook", "config.yaml")
    if os.path.exists(config_file):
        with open(config_file, "r") as f:
            data = yaml.safe_load(f)
            print(f"Vault Title: {data.get('name')}")

if __name__ == "__main__":
    inspect_vault("./notebooks/Showcase")
```

---

## 4. Shell / Bash Code Block

```bash
# Build and run Newtbook with Docker Compose
docker compose up -d --build

# Inspect running containers
docker compose ps
```

---

## 5. Untagged Code Block

```
// Raw notes or command outputs without language metadata
System initialized on port 8080.
All services operational.
```

Next: Explore [[05 - Media & Attachments|Local Media & Attachments →]].
