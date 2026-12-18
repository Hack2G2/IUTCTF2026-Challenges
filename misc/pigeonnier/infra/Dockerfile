ARG OPENSSH_VERSION=10.6p1
ARG OPENSSH_SHA256=a9dc9565dffe8640f64d863cd29a32bc4a3dbdec0566a7fc44c5d6ee767d5f39

FROM docker.io/library/alpine:3.24 AS build
ARG OPENSSH_VERSION
ARG OPENSSH_SHA256
RUN apk add --no-cache build-base openssl-dev zlib-dev linux-headers curl
WORKDIR /src
RUN curl -fsSLo ssh.tgz "https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-${OPENSSH_VERSION}.tar.gz" \
 && echo "${OPENSSH_SHA256}  ssh.tgz" | sha256sum -c - \
 && tar xzf ssh.tgz --strip-components=1
RUN ./configure --prefix=/opt/ssh --sysconfdir=/opt/ssh/etc --without-pam --with-privsep-path=/var/empty \
 && make -j"$(nproc)" && make install-nokeys

FROM docker.io/library/alpine:3.24
RUN apk add --no-cache libcrypto3 zlib openssl
COPY --from=build /opt/ssh /opt/ssh
COPY sshd_config banner.txt /opt/ssh/etc/
COPY motd /etc/motd
RUN set -e; \
    H="$(openssl passwd -6 "$(head -c 24 /dev/urandom | base64)")"; \
    echo "kevin:*:1000:1000:Kevin:/home/kevin:/bin/sh" >> /etc/passwd; \
    echo "stagiaire:${H}:1001:1001:Le stagiaire:/home/stagiaire:/bin/sh" >> /etc/passwd; \
    echo "kevin:x:1000:" >> /etc/group; echo "stagiaire:x:1001:" >> /etc/group; \
    mkdir -p /home/kevin /home/stagiaire /var/empty; \
    chown -R 1000:1000 /home/kevin; chmod 0755 /home/kevin; \
    /opt/ssh/bin/ssh-keygen -q -t ed25519 -N '' -f /opt/ssh/etc/ssh_host_ed25519_key; \
    chown 1000:1000 /opt/ssh/etc/ssh_host_ed25519_key; \
    apk del openssl
USER kevin
EXPOSE 2222
STOPSIGNAL SIGTERM
ENTRYPOINT ["/opt/ssh/sbin/sshd", "-D", "-e", "-f", "/opt/ssh/etc/sshd_config"]
