#!/usr/bin/env bash
# Prints the release notes as Markdown (task-113): first the build description in
# Portuguese and English (what each asset is, how to install, the unsigned-app warnings,
# and where the Android APK lives -- it is NOT a release asset here: the native APK is
# built and signed by its own front, same signing key for its auto-update, and published
# as apk-latest/reborn-338-native.apk; android/update.json points there), then the commits
# between the previous
# release tag and this one, grouped by the area prefix of their subject, without the backlog:
# commits, each with the task ids of its `Task:` lines. It is the body of the draft release
# (release.yml) and runs locally for a preview:
#
#   scripts/changelog.sh v2026.1028.1930                  # since the latest earlier release tag
#   scripts/changelog.sh v2026.1020.1000 v2026.1028.1930  # since a given tag
#   scripts/changelog.sh HEAD                             # a preview of the next release
#   scripts/changelog.sh --since abc1234 v2026.1028.1930  # since a commit (the first release)
#
# NEW is a tag or any revision. Without PREV the previous release tag is the greatest tag
# matching ^v[0-9]{4}\.[0-9]{4}\.[0-9]{4}$ in NEW's history, other than NEW itself (the form is
# zero-padded, so the text order is the version order). With no such tag (the first release), and without
# --since, the whole history up to NEW is listed and the text says so. The tags are read from
# the repository the script runs in.
#
# Areas, in this order: engine, player, cli, ui, tools, tests, docs; a subject with none of them
# (or no prefix) goes to "other". A prefix may name several areas, comma-separated
# (`player,cli,ui: ...`, AGENTS.md): the commit is listed once, under its first known area,
# with the others after its task ids ("also cli, ui"). Commits whose areas are all backlog are
# left out, merge commits are skipped.
set -euo pipefail

since=
if [ "${1:-}" = "--since" ]; then
    since=${2:?usage: scripts/changelog.sh [--since REV] [PREV] NEW}
    shift 2
fi
case $# in
    1) prev='' new=$1 ;;
    2) prev=$1 new=$2 ;;
    *)
        echo "usage: scripts/changelog.sh [--since REV] [PREV] NEW" >&2
        exit 1
        ;;
esac
git rev-parse --verify --quiet "$new^{commit}" >/dev/null || {
    echo "not a revision: $new" >&2
    exit 1
}

pattern='^v[0-9]{4}\.[0-9]{4}\.[0-9]{4}$'
if [ -z "$prev" ] && [ -z "$since" ]; then
    # the latest release tag in NEW's history other than NEW itself, in version order (NEW may
    # be HEAD or a commit, which a text comparison with the tags would not order)
    prev=$(git tag --merged "$new" --list 'v*' | { grep -E "$pattern" || true; } |
        { grep -vxF "$new" || true; } | LC_ALL=C sort | tail -n 1)
fi
if [ -n "$prev" ]; then
    git rev-parse --verify --quiet "$prev^{commit}" >/dev/null || {
        echo "not a revision: $prev" >&2
        exit 1
    }
    range="$prev..$new"
    from="since $prev"
elif [ -n "$since" ]; then
    git rev-parse --verify --quiet "$since^{commit}" >/dev/null || {
        echo "not a revision: $since" >&2
        exit 1
    }
    range="$since..$new"
    from="since $since (not included)"
else
    range=$new
    from="in the first release (all of the history)"
fi

# One record per commit: subject, US, body (RS ends a record). awk groups and prints.
git log --no-merges --format='%s%x1f%b%x1e' "$range" | LC_ALL=C awk -v from="$from" -v new="$new" '
BEGIN {
    RS = "\036"; FS = "\037"
    n = split("engine player cli ui tools tests docs other", order, " ")
    heading["engine"] = "engine (motor)"; heading["player"] = "player (tocador)"
    heading["cli"] = "cli (linha de comando)"; heading["ui"] = "ui (interface)"
    heading["tools"] = "tools (ferramentas)"; heading["tests"] = "tests (testes)"
    heading["docs"] = "docs (documentação)"; heading["other"] = "other (outros)"
    for (k = 1; k < n; k++) known[order[k]] = 1
    total = 0; listed = 0
}
{
    subj = $1; body = $2
    sub(/^\n/, "", subj)
    if (subj == "") next
    total++
    area = "other"; text = subj; also = ""
    if (match(subj, /^[a-z]+(,[a-z]+)*: /)) {
        na = split(substr(subj, 1, RLENGTH - 2), as, ",")
        backlog_only = 1; first = ""; delete got
        for (i = 1; i <= na; i++) {
            if (as[i] != "backlog") backlog_only = 0
            if (!(as[i] in known) || (as[i] in got)) continue
            got[as[i]] = 1
            if (first == "") first = as[i]
            else also = also (also == "" ? "" : ", ") as[i]
        }
        if (backlog_only) next
        if (first != "") { area = first; text = substr(subj, RLENGTH + 1) }
        else also = ""
    }
    # the task ids of the Task: lines of the body
    nb = split(body, lines, "\n"); ids = ""; delete seen
    for (i = 1; i <= nb; i++) {
        if (lines[i] !~ /^Task:/) continue
        l = lines[i]
        while (match(l, /task-[0-9]+/)) {
            id = substr(l, RSTART, RLENGTH)
            if (!(id in seen)) { seen[id] = 1; ids = ids (ids == "" ? "" : ", ") id }
            l = substr(l, RSTART + RLENGTH)
        }
    }
    count[area]++
    note = ids
    if (also != "") note = note (note == "" ? "" : "; ") "also " also
    items[area, count[area]] = "- " text (note == "" ? "" : " (" note ")")
    listed++
}
END {
    printf "## Português\n\n"
    printf "Reborn 338 %s — build de release (tag %s). Todos os apps numa release só:\n\n", new, new
    printf "- **macOS (Intel e Apple silicon)**: \140OpenRB-338-*-universal-apple-darwin.dmg\140 — um DMG universal com OpenRB-338.app, Live PA.app, o CLI orb/orb-play dentro do app e os 5 plugins VST3 na pasta VST3. Arraste os apps para Aplicativos e copie os .vst3 para ~/Library/Audio/Plug-Ins/VST3.\n"
    printf "- **Windows (x64 e arm64)**: \140OpenRB-338-*-universal-setup.exe\140 — um instalador universal completo (app, Live PA, orb e os 5 VST3 opcionais; instala a build do seu PC).\n"
    printf "- **Linux (x86_64 e aarch64)**: \140OpenRB-338-*-universal-linux.sh\140 — um arquivo universal com os dois AppImages (`chmod +x` e rode; extrai e roda o da sua máquina), tarballs com os binários e tarball só dos plugins VST3.\n"
    printf "- **Android**: o APK nativo não entra nesta release — ele é buildado e assinado pela frente do APK (mesma chave de assinatura do auto-update) e publicado em https://github.com/esaaraujo-lab/Reborn-338/releases/download/apk-latest/reborn-338-native.apk\n"
    printf "- \140SHA256SUMS.txt\140 confere todos os arquivos; \140desktop-update.json\140 é o manifesto de atualização desktop.\n\n"
    printf "Os apps desktop não são assinados com certificado (macOS: assinatura ad-hoc, sem notarização; Windows: sem assinatura), então o sistema avisa na primeira abertura: no macOS use o \140Allow OpenRB-338.command\140 do DMG ou Ajustes > Privacidade e Segurança > Abrir Mesmo Assim; no Windows, Mais informações > Executar mesmo assim. O plugin é um instrumento VST3 (o CLAP foi removido: apague um OpenRB-338.clap de release antiga à mão e troque o plugin no projeto da DAW).\n\n"
    printf "## English\n\n"
    printf "Reborn 338 %s — release build (tag %s). Every app in one release:\n\n", new, new
    printf "- **macOS (Intel and Apple silicon)**: \140OpenRB-338-*-universal-apple-darwin.dmg\140 — one universal DMG with OpenRB-338.app, Live PA.app, the orb/orb-play CLI inside the app and the five VST3 plugins in the VST3 folder. Drag the apps onto Applications and copy the .vst3 bundles to ~/Library/Audio/Plug-Ins/VST3.\n"
    printf "- **Windows (x64 and arm64)**: \140OpenRB-338-*-universal-setup.exe\140 — one universal complete installer (app, Live PA, orb and the five optional VST3 plugins; it installs the build for your PC).\n"
    printf "- **Linux (x86_64 and aarch64)**: \140OpenRB-338-*-universal-linux.sh\140 — one universal file with both AppImages (`chmod +x` and run it; it extracts and runs the one for your machine), binary tarballs and a plugins-only VST3 tarball.\n"
    printf "- **Android**: the native APK is not part of this release — it is built and signed by the APK front (same signing key as its auto-update) and published at https://github.com/esaaraujo-lab/Reborn-338/releases/download/apk-latest/reborn-338-native.apk\n"
    printf "- \140SHA256SUMS.txt\140 checks every file; \140desktop-update.json\140 is the desktop update manifest.\n\n"
    printf "The desktop apps carry no certificate signature (macOS: ad hoc only, no notarization; Windows: unsigned), so the system warns on first open: on macOS use the \140Allow OpenRB-338.command\140 in the DMG or Settings > Privacy & Security > Open Anyway; on Windows, More info > Run anyway. The plugin is a VST 3 instrument. The CLAP format was dropped: delete an OpenRB-338.clap of an earlier release by hand and replace the plugin in your DAW project.\n\n"
    printf "## Changes / Mudanças\n\n"
    printf "Changes %s up to %s: %d commits, %d listed (backlog commits are left out).\n",
        from, new, total, listed
    for (k = 1; k <= n; k++) {
        a = order[k]
        if (!count[a]) continue
        printf "\n### %s\n\n", heading[a]
        for (j = 1; j <= count[a]; j++) print items[a, j]
    }
}'
