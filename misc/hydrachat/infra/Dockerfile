FROM docker.io/library/golang:1.24-alpine AS build
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download
COPY *.go ./
RUN CGO_ENABLED=0 go build -mod=readonly -trimpath -ldflags="-s -w" -o /hydrachat .

FROM docker.io/library/alpine:3.22
RUN apk add --no-cache bash
COPY --from=build /hydrachat /hydrachat
COPY entrypoint.sh /entrypoint.sh
ENV BOT_PERIOD=40s
USER 65532:65532
EXPOSE 2222
ENTRYPOINT ["/bin/bash", "/entrypoint.sh"]
