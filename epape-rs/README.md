# [OpenEPaperLink](https://github.com/OpenEPaperLink/OpenEPaperLink) protocol in pure Rust

This repo aims at providing an API to the OpenEPaperLink (OEPL) protocol. Technically, the OEPL protocol consists of two parts:
- Tag (e.g. some Solum-based epaper tag) to Antenna (an ESP C6 or a repurposed tag)
- Antenna to User (in OEPL, the user is usually an ESP S3)

This repo (for now) only aims to implement the second part. The protocol between the tag and the antenna seems to be similar though, but has not been tested yet with this repo.

## Providing an IO Adapter

This crates is `no_std` compatible. The main difference lies in what traits are used to perform IO, expressed in an `ExactIOAdapter` implementation:
- If you have a `futures` based environment, enable the `futures` feature. This will allow you to use `futures`' `AsyncRead` and `AsyncWrite` as the IO adapter.
- If you have `std`, enable the `std` feature. This will do the same as the `futures` feature, but additionally enable `std` features of dependencies, possibly providing some helpful implementations for `std` traits.
- In an embedded environment, you may enable the `embedded-io` feature and use the `embedded_io_async::Read` and `embedded_io_async::Write` traits.
- Otherwise, you can implement the trait yourself.

## Providing a TagDB

A TagDB is an abstraction over the actual user-side logic of the protocol: "When a tag checks in and asks for new data, what do we reply with?"

As a library, this crate does not provide any such logic by itself. Instead, you must implement the `TagDB` trait. Note that its methods are accessed by immutable reference, so you may want to use interior mutability.

## Usage

```rust
let io = todo!("Provide your IO implementation here");
let tag_db = todo!("Provide your TagDB implementation here");
epape_rs::run_oepl_protocol(&io, &tag_db).await.unwrap();
```