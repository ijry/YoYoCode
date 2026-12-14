# Git Bash cannot pass a POSIX flock to native Windows Python. Hold a byte
# lock until the last writer of the checkpoint's pipe closes.
coproc CP_LOCK {
  exec "$PYTHON" -c 'import errno, msvcrt, sys
with open(sys.argv[1], "a+b") as lock:
    lock.seek(0)
    try:
        msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
    except OSError as exc:
        if exc.errno != errno.EACCES:
            raise
        print("busy", flush=True)
        sys.exit(1)
    print("ready", flush=True)
    sys.stdin.buffer.read(1)' "$CP_LOGS/.lock"
}
exec 9>&"${CP_LOCK[1]}" || die "无法创建锁管道"
IFS= read -r lock_status <&"${CP_LOCK[0]}" || die "无法获取检查点锁"
case "$lock_status" in
  ready*) ;;
  busy*) die "另一个检查点正在跑" ;;
  *) die "检查点锁状态异常" ;;
esac
