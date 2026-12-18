FROM docker.io/oven/bun:1.4.4 AS build
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile --production
COPY src ./src
RUN bun build --compile --minify-whitespace --minify-syntax \
      --target bun --outfile server src/index.ts

FROM gcr.io/distroless/base-debian12:nonroot
WORKDIR /app
COPY --from=build /app/server ./server
ENV NODE_ENV=production

USER nonroot
EXPOSE 3000
CMD ["./server"]
