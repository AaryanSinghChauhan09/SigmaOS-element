# SigmaOS-element — Agent Guidelines

## Component Purpose
Element/Matrix client config manager (rooms, servers, env-var tokens) in Rust.

## Principles Applied
- Single Responsibility
- Error Handling
- Memory Safety
- Safe Concurrency

## Do Not
- Use unsafe code
- Hardcode credentials
- Skip error handling

## Testing
Run: cargo test
