#!/bin/sh
# Dieu khien rlt-account-server tren Mac mini (LaunchAgent cua nguoi dung hien tai).
L=vn.sayboth.account-server
P=/Users/nguyenmanh/Library/LaunchAgents/$L.plist
U=$(id -u)
case "$1" in
  start)   launchctl bootstrap gui/$U "$P" ;;
  stop)    launchctl bootout gui/$U/$L ;;
  restart) launchctl kickstart -k gui/$U/$L ;;
  status)  launchctl print gui/$U/$L | grep -E "state =|pid =|runs =|last exit"; curl -s http://127.0.0.1:8787/healthz; echo ;;
  logs)    tail -n 50 /Users/Shared/rlt-server/logs/server.out.log /Users/Shared/rlt-server/logs/server.err.log ;;
  *) echo "dung: $0 start|stop|restart|status|logs"; exit 2 ;;
esac
