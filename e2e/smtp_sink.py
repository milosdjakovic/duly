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
