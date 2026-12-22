#!/usr/bin/env bash
# Starts an SSH, SMB, FTP, FTPS and WebDAV server for the tests, each with an empty folder.
# Changes users and settings of the machine, so it belongs in the container of the Dockerfile.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
user=tester
password='pass word'
files=/srv/remote
run=/run/remote

rm -rf "$files" "$run"
mkdir -p "$run" /run/sshd /var/run/vsftpd/empty
id "$user" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$user"
echo "$user:$password" | chpasswd
for name in sftp smb ftp ftps dav; do
  install -d -o "$user" -g "$user" "$files/$name"
done
install -d -o "$user" -g "$user" "$files/links" "$files/kept"
install -o "$user" -g "$user" /dev/null "$files/kept/file"
ln -s "$files/kept" "$files/links/link"
chown "$user" "$files"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 30 \
  -subj /CN=localhost -keyout "$run/key.pem" -out "$run/cert.pem" 2>/dev/null
cat "$run/key.pem" "$run/cert.pem" >"$run/both.pem"

ssh-keygen -q -t ed25519 -N '' -f "$run/host_key"
/usr/sbin/sshd -f /dev/null -p 2222 -h "$run/host_key" -o PasswordAuthentication=yes \
  -o UsePAM=yes -o "Subsystem=sftp internal-sftp" -E "$run/sshd.log"

cat >"$run/smb.conf" <<CONF
[global]
  server role = standalone server
  smb ports = 4450
  disable netbios = yes
  private dir = $run
  lock directory = $run
  state directory = $run
  cache directory = $run
  pid directory = $run
  ncalrpc dir = $run/rpc
  log file = $run/smb.log
[files]
  path = $files/smb
  read only = no
[fixed]
  path = $files/smb
  read only = yes
CONF
printf '%s\n%s\n' "$password" "$password" | smbpasswd -c "$run/smb.conf" -s -a "$user" >/dev/null
smbd -D -s "$run/smb.conf"

cat >"$run/vsftpd.conf" <<CONF
listen=YES
listen_port=2121
background=YES
anonymous_enable=NO
local_enable=YES
write_enable=YES
local_root=$files/ftp
pasv_min_port=2100
pasv_max_port=2120
seccomp_sandbox=NO
pam_service_name=sshd
CONF
vsftpd "$run/vsftpd.conf"

python3 "$here/ftps.py" "$files/ftps" "$run/both.pem" "$user" "$password" >"$run/ftps.log" 2>&1 &

printf '%s' "$password" | htpasswd -i -c "$run/users" "$user" 2>/dev/null
chmod 644 "$run/users"
cat >"$run/apache.conf" <<CONF
ServerRoot /etc/apache2
ServerName localhost
PidFile $run/apache.pid
ErrorLog $run/apache.log
User $user
Group $user
Listen 8081
Listen 8444
$(for module in mpm_event authn_core authn_file authz_core authz_user auth_basic dav dav_fs ssl socache_shmcb; do
  echo "LoadModule ${module}_module /usr/lib/apache2/modules/mod_$module.so"
done)
DavLockDB $run/dav.lock
DocumentRoot $files
Alias / $files/
<Directory $files>
  Dav On
  AuthType Basic
  AuthName files
  AuthUserFile $run/users
  Require valid-user
</Directory>
<VirtualHost *:8444>
  SSLEngine on
  SSLCertificateFile $run/cert.pem
  SSLCertificateKeyFile $run/key.pem
</VirtualHost>
CONF
sed -i '/^Alias/d' "$run/apache.conf"
chown "$user" "$run"
apache2 -f "$run/apache.conf"

echo "Servers are ready."
wait
