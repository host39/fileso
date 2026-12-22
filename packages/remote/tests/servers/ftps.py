"""FTP over TLS with exact listings (MLSD), which vsftpd does not have."""

import sys

from pyftpdlib.authorizers import DummyAuthorizer
from pyftpdlib.handlers import TLS_FTPHandler
from pyftpdlib.servers import FTPServer

folder, certificate, user, password = sys.argv[1:]
authorizer = DummyAuthorizer()
authorizer.add_user(user, password, folder, perm="elradfmwMT")


class Handler(TLS_FTPHandler):
    certfile = certificate
    tls_control_required = True
    tls_data_required = True
    passive_ports = range(2140, 2160)


Handler.authorizer = authorizer
FTPServer(("0.0.0.0", 2122), Handler).serve_forever()
