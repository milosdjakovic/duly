"""A tiny SMTP server for the e2e run: takes every email on 127.0.0.1 and keeps it, so flows can
check what the app sent. `refuse = True` makes it answer 550 to every recipient."""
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
