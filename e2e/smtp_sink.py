"""Tiny mail servers for the e2e run, on 127.0.0.1. `Sink` (SMTP) takes every email and keeps it,
so flows can check what the app sent; `refuse = True` makes it answer 550 to every recipient.
`ImapSink` takes the copies the app appends to Sent (MAIL-17) into its folders and keeps them."""
import socketserver
import threading


class Sink:
    def __init__(self):
        self.mails = []  # {"from", "to": [...], "auth", "data"}
        self.refuse = False
        sink = self

        class Handler(socketserver.StreamRequestHandler):
            def say(self, s):
                self.wfile.write(s.encode())

            def handle(self):
                self.say("220 e2e ESMTP\r\n")
                mail, auth = None, None
                while True:
                    line = self.rfile.readline().decode(errors="replace")
                    if not line:
                        return
                    up = line.upper()
                    if up.startswith(("EHLO", "HELO")):
                        self.say("250-e2e\r\n250-AUTH PLAIN LOGIN\r\n250 8BITMIME\r\n")
                    elif up.startswith("AUTH"):
                        auth = line.strip()
                        self.say("235 ok\r\n")
                    elif up.startswith("MAIL FROM"):
                        mail = {"from": line.strip(), "to": [], "auth": auth, "data": ""}
                        self.say("250 ok\r\n")
                    elif up.startswith("RCPT TO"):
                        if sink.refuse:
                            self.say("550 no such user\r\n")
                        else:
                            mail["to"].append(line.strip())
                            self.say("250 ok\r\n")
                    elif up.startswith("DATA"):
                        self.say("354 go\r\n")
                        while True:
                            l = self.rfile.readline().decode(errors="replace")
                            if not l or l == ".\r\n":
                                break
                            mail["data"] += l
                        sink.mails.append(mail)
                        self.say("250 queued\r\n")
                    elif up.startswith("QUIT"):
                        self.say("221 bye\r\n")
                        return
                    else:
                        self.say("250 ok\r\n")

        class Server(socketserver.ThreadingTCPServer):
            daemon_threads = True
            allow_reuse_address = True

        self.server = Server(("127.0.0.1", 0), Handler)
        self.port = self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, daemon=True).start()


class ImapSink:
    """Folders `Archive` and `Sent` (marked \\Sent); keeps every APPEND as {"folder", "flags", "message"}."""

    def __init__(self):
        self.appended = []
        sink = self

        class Handler(socketserver.StreamRequestHandler):
            def say(self, s):
                self.wfile.write(s.encode())

            def handle(self):
                self.say("* OK e2e IMAP ready\r\n")
                while True:
                    line = self.rfile.readline().decode(errors="replace").rstrip("\r\n")
                    if not line:
                        return
                    tag, _, rest = line.partition(" ")
                    up = rest.upper()
                    if up.startswith("LOGIN"):
                        self.say(f"{tag} OK signed in\r\n")
                    elif up.startswith("LIST"):
                        self.say('* LIST (\\HasNoChildren) "/" "Archive"\r\n')
                        self.say('* LIST (\\HasNoChildren \\Sent) "/" "Sent"\r\n')
                        self.say(f"{tag} OK listed\r\n")
                    elif up.startswith("APPEND"):
                        folder = rest.split('"')[1]
                        flags = rest.split("(")[1].split(")")[0]
                        n = int(rest.rsplit("{", 1)[1].rstrip("}"))
                        if folder not in ("Archive", "Sent"):
                            self.say(f"{tag} NO [TRYCREATE] No such folder\r\n")
                            continue
                        self.say("+ go ahead\r\n")
                        message = self.rfile.read(n)
                        self.rfile.readline()
                        sink.appended.append({"folder": folder, "flags": flags, "message": message.decode(errors="replace")})
                        self.say(f"{tag} OK appended\r\n")
                    elif up.startswith("LOGOUT"):
                        self.say(f"* BYE\r\n{tag} OK bye\r\n")
                        return
                    else:
                        self.say(f"{tag} BAD unknown\r\n")

        class Server(socketserver.ThreadingTCPServer):
            daemon_threads = True
            allow_reuse_address = True

        self.server = Server(("127.0.0.1", 0), Handler)
        self.port = self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, daemon=True).start()


class OAuthSink:
    """A fake Google and Microsoft for accounts that sign in (MAIL-20, #6): `/<provider>/auth`
    signs in at once as `email` and sends the browser back, `/token` hands out tokens, `/send`
    takes the email (Gmail's raw, Outlook's base64) and keeps it in `sent`. The app reaches it
    through AGENT_OAUTH."""

    def __init__(self, email="signed-in@example.com"):
        import base64
        import json
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
        from urllib.parse import parse_qs, urlencode, urlsplit

        self.email = email
        self.sent = []  # {"provider", "auth", "message"}
        self.tokens = []  # each token request's form
        sink = self

        def jwt(email):
            claims = base64.urlsafe_b64encode(json.dumps({"email": email}).encode()).decode().rstrip("=")
            return f"e30.{claims}.sig"

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def answer(self, status, body=b"", headers=None):
                self.send_response(status)
                for k, v in (headers or {}).items():
                    self.send_header(k, v)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                url = urlsplit(self.path)
                if url.path.endswith("/auth"):
                    q = {k: v[0] for k, v in parse_qs(url.query).items()}
                    back = q["redirect_uri"] + "?" + urlencode({"code": "e2e-code", "state": q["state"]})
                    self.answer(302, headers={"Location": back})
                else:
                    self.answer(404)

            def do_POST(self):
                body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
                provider = self.path.split("/")[1]
                if self.path.endswith("/token"):
                    form = {k: v[0] for k, v in parse_qs(body.decode()).items()}
                    sink.tokens.append(form)
                    out = {"access_token": "e2e-access", "refresh_token": "e2e-refresh"}
                    if form.get("grant_type") == "authorization_code":
                        out["id_token"] = jwt(sink.email)
                    self.answer(200, json.dumps(out).encode(), {"Content-Type": "application/json"})
                elif self.path.endswith("/send"):
                    message = body if provider == "google" else base64.b64decode(body)
                    sink.sent.append({"provider": provider, "auth": self.headers.get("Authorization"),
                                      "message": message.decode(errors="replace")})
                    self.answer(200 if provider == "google" else 202, b"{}")
                else:
                    self.answer(404)

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
