FROM docker.io/library/rust:1-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM docker.io/library/busybox:1.37.0 AS shell

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /src/target/release/kevinbank /kevinbank
COPY --from=shell /bin/busybox /bin/sh
COPY entrypoint.sh /entrypoint.sh
USER nonroot
EXPOSE 8080
ENTRYPOINT ["/bin/sh", "/entrypoint.sh"]
