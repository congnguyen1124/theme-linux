#!/usr/bin/env bash
# Quote an absolute executable path for the two escaping layers of Desktop Entry
# Exec values. This is not shell quoting; it follows the freedesktop specification.
cn_desktop_exec_quote() {
    local cn_value="$1" cn_char cn_index cn_result='"'
    # '%' in the executable token is rejected: some launchers check that token
    # before field-code expansion and cannot resolve an escaped '%%' path.
    if [[ "$cn_value" != /* || "$cn_value" == *=* || "$cn_value" == *%* || "$cn_value" == *$'\n'* ||
        "$cn_value" == *$'\r'* || "$cn_value" == *$'\t'* ]]; then
        printf '%s\n' 'The executable path cannot be represented by this desktop entry.' >&2
        return 1
    fi
    for (( cn_index=0; cn_index<${#cn_value}; cn_index++ )); do
        cn_char="${cn_value:cn_index:1}"
        case "$cn_char" in
            '\') cn_result+='\\\\' ;;
            '"') cn_result+='\\"' ;;
            '$') cn_result+='\\$' ;;
            '`') cn_result+='\\`' ;;
            *) cn_result+="$cn_char" ;;
        esac
    done
    cn_result+='"'
    printf '%s' "$cn_result"
}
