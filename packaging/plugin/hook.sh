# A hook of the plugin. Without a program for this computer it says so once, and changes nothing.
root=${0%/hooks/*}
program=$root/$(uname -s)-$(uname -m)/setsuzoku
[ -x "$program" ] && exec "$program" hook "$1" --plugin
said=${CLAUDE_PLUGIN_DATA:-}/said
if [ "$1" = start ] && [ -n "${CLAUDE_PLUGIN_DATA:-}" ] && [ ! -e "$said" ] && mkdir -p "$CLAUDE_PLUGIN_DATA" && : > "$said"; then
    echo '{"systemMessage": "setsuzoku: the plugin holds no program for this computer, so it does nothing. It runs on Linux, x86-64 and arm64."}'
fi 2> /dev/null
exit 0
