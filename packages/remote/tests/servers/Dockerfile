# Real servers for `scripts/test-remote.sh`. Never use this for anything else: the password is
# in `start.sh`.
FROM ubuntu:24.04
RUN apt-get update \
  && apt-get install -y --no-install-recommends \
    apache2 openssh-server openssl python3-openssl python3-pyftpdlib samba vsftpd \
  && rm -rf /var/lib/apt/lists/*
COPY start.sh ftps.py /servers/
CMD ["bash", "/servers/start.sh"]
