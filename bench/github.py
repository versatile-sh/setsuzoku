"""Answers as github.com inside the container of plugin.sh: one git repository, and the files of one release."""

import http.server
import os
import pathlib
import ssl
import subprocess
import sys

release, repositories, certificate, key = sys.argv[1:]


class Answer(http.server.BaseHTTPRequestHandler):
    def git(self, body=b""):
        path, _, query = self.path.partition("?")
        env = os.environ | {
            "GIT_PROJECT_ROOT": repositories,
            "GIT_HTTP_EXPORT_ALL": "1",
            "PATH_INFO": path,
            "QUERY_STRING": query,
            "REQUEST_METHOD": self.command,
            "CONTENT_TYPE": self.headers.get("Content-Type", ""),
            "HTTP_CONTENT_ENCODING": self.headers.get("Content-Encoding", ""),
            "GIT_PROTOCOL": self.headers.get("Git-Protocol", ""),
        }
        said = subprocess.run(["git", "http-backend"], input=body, env=env, capture_output=True).stdout
        head, _, text = said.partition(b"\r\n\r\n")
        lines = [line.split(": ", 1) for line in head.decode().split("\r\n")]
        status = next((int(value.split()[0]) for name, value in lines if name == "Status"), 200)
        self.give(status, text, [line for line in lines if line[0] != "Status"])

    def give(self, status, text, lines=()):
        self.send_response(status)
        for name, value in lines:
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(text)))
        self.end_headers()
        self.wfile.write(text)

    def do_GET(self):
        if "/releases/download/" not in self.path:
            return self.git()
        file = pathlib.Path(release, self.path.rsplit("/", 1)[1])
        self.give(200, file.read_bytes()) if file.is_file() else self.give(404, b"")

    def do_POST(self):
        self.git(self.rfile.read(int(self.headers["Content-Length"])))


server = http.server.ThreadingHTTPServer(("0.0.0.0", 443), Answer)
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(certificate, key)
server.socket = context.wrap_socket(server.socket, server_side=True)
server.serve_forever()
