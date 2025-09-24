##  初始化项目，git
git init .
git config user.name "smile921.org"
git config user.email "smile921@smile.org"
touch .gitignore
touch readme.md
## 初始化api-axum
touch Cargo.toml
mkdir src
touch src/main.rs
cargo run

## 依赖排查
cargo tree | grep hyper

│   ├── hyper v1.7.0
│   ├── hyper-util v0.1.17
│   │   ├── hyper v1.7.0 (*)
cargo update



