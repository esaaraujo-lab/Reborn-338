#!/usr/bin/env python3
"""Builds the GitHub Pages site into one folder (task-212).

    tools/build_site.py --tag v2026.1117.1748 --out _site [--release-sizes] [--check-urls]
        [--web DIR] [--live DIR]

The landing page is site/ (index.html, style.css, app.js, detect.js, img/, fonts/). The download
links are written into the HTML at build time from the release TAG: the asset names are the ones
scripts/release-assets.sh checks, built from the tag's version, so the visitor's browser never
calls the GitHub API. --release-sizes reads the release's assets with `gh release view` and
writes each file's size on its button (without it a button names the format only); it fails
when the release lacks a file the page links. --check-urls sends an HTTP HEAD for every link
and fails on any that does not answer 200 (a draft release's assets are not public, so the
check fails until it is published). --web DIR copies the web app's build to OUT/web/ (task-175).
--live DIR copies the Live PA web app's build to OUT/live/ (the separate live-performance app,
scripts/build-live-web.sh); the old DJ app's route OUT/live-pa/ redirects to it.
"""
import argparse
import html
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = "https://github.com/esaaraujo-lab/Reborn-338"
# where the site is served: the canonical address, the link preview's and the sitemap's
SITE_URL = "https://esaaraujo-lab.github.io/Reborn-338/"
DESCRIPTION = ("Free, open-source ReBirth RB-338: two 303s, 808, 909 and RBR 707. "
               "Standalone, Live PA, web app and VST3 plugins for macOS, Windows, Linux.")
# the collections the catalog and radio play from: our forks of pingw33n's originals
SONGS_ZIP = "https://github.com/esaaraujo-lab/rb-songs/archive/refs/heads/main.zip"
MODS_ZIP = "https://github.com/esaaraujo-lab/rb-mods/archive/refs/heads/main.zip"
# GitHub makes these two zips on request and sends no length, so no size is claimed
SONGS_DETAIL = ".zip"
MODS_DETAIL = ".zip"

MAC = {"arm64": "aarch64-apple-darwin", "x64": "x86_64-apple-darwin"}
WIN = {"x64": "x86_64-pc-windows-msvc", "arm64": "aarch64-pc-windows-msvc"}
LIN = {"x64": "x86_64-unknown-linux-gnu", "arm64": "aarch64-unknown-linux-gnu"}
ARCH_LABEL = {"arm64": "ARM64", "x64": "x64"}
MAC_LABEL = {"arm64": "Apple silicon", "x64": "Intel"}
LINUX_APPIMAGE = {"arm64": "aarch64", "x64": "x86_64"}


def asset(id, os_, arch, roles, label, note, name, version=None):
    return dict(id=id, os=os_, arch=arch, roles=roles, label=label, note=note, name=name,
                version=version)


def assets(version):
    """Every download of the page. roles: app, plugin (the buttons), archive (plain packages)."""
    v = version
    out = []
    # one universal .dmg for both Mac architectures from 2026.1216 on
    # (the .tar.gz below stay per arch); older releases carry per-arch .dmgs
    if v >= "2026.1216":
        out.append(asset("mac-universal-dmg", "mac", "universal", ["app", "plugin"],
                         "macOS, Intel and Apple silicon (universal)",
                         "standalone and plugins, .dmg",
                         f"OpenRB-338-{v}-universal-apple-darwin.dmg"))
    else:
        for arch in ("arm64", "x64"):
            out.append(asset(f"mac-{arch}-dmg", "mac", arch, ["app", "plugin"],
                             f"macOS, {MAC_LABEL[arch]}",
                             "standalone and plugins, .dmg",
                             f"OpenRB-338-{v}-{MAC[arch]}.dmg"))
    # one universal Windows setup and one universal Linux file after 2026.1217.1423
    # (the last release with per-arch setup/AppImage); older releases keep those names
    if v > "2026.1217.1423":
        out.append(asset("windows-universal-setup", "windows", "universal", ["app", "plugin"],
                         "Windows, x64 and ARM64 (universal)",
                         "standalone and plugins, .exe",
                         f"OpenRB-338-{v}-universal-setup.exe"))
        out.append(asset("linux-universal", "linux", "universal", ["app"],
                         "Linux, x64 and ARM64 (universal)",
                         "standalone, universal .sh (both AppImages)",
                         f"OpenRB-338-{v}-universal-linux.sh"))
    else:
        for arch in ("x64", "arm64"):
            out.append(asset(f"windows-{arch}-setup", "windows", arch, ["app", "plugin"],
                             f"Windows, {ARCH_LABEL[arch]}", "standalone and plugins, .exe",
                             f"OpenRB-338-{v}-{arch}-setup.exe"))
        for arch in ("x64", "arm64"):
            out.append(asset(f"linux-{arch}-appimage", "linux", arch, ["app"],
                             f"Linux, {ARCH_LABEL[arch]}", "standalone, AppImage",
                             f"OpenRB-338-{v}-{LINUX_APPIMAGE[arch]}.AppImage"))
    for arch in ("x64", "arm64"):
        out.append(asset(f"linux-{arch}-tar", "linux", arch, ["plugin", "archive"],
                         f"Linux, {ARCH_LABEL[arch]}", "archive, .tar.gz",
                         f"OpenRB-338-{v}-{LIN[arch]}.tar.gz"))
    # the Linux plugin tarballs: the suite's five VST3 bundles per target
    for arch in ("x64", "arm64"):
        out.append(asset(f"linux-{arch}-plugins-tar", "linux", arch, ["plugin", "archive"],
                         f"Linux, {ARCH_LABEL[arch]}", "plugins, .tar.gz",
                         f"OpenRB-338-Plugins-{v}-{LIN[arch]}.tar.gz"))
    # the plain archives with the two binaries
    for arch in ("arm64", "x64"):
        out.append(asset(f"mac-{arch}-tar", "mac", arch, ["archive"],
                         f"macOS, {MAC_LABEL[arch]}", "archive, .tar.gz",
                         f"OpenRB-338-{v}-{MAC[arch]}.tar.gz"))
    for arch in ("x64", "arm64"):
        out.append(asset(f"windows-{arch}-zip", "windows", arch, ["archive"],
                         f"Windows, {ARCH_LABEL[arch]}", "portable archive, .zip",
                         f"OpenRB-338-{v}-{WIN[arch]}.zip"))
    out.append(asset("sums", None, None, ["archive"], "Checksums", "SHA256SUMS.txt",
                     "SHA256SUMS.txt"))
    return out


def link(tag, a):
    return f"{REPO}/releases/download/{tag}/{a['name']}"


def file_format(name):
    """What a button says is downloaded: .dmg, .exe, AppImage, .tar.gz, .zip."""
    if name.endswith(".tar.gz"):
        return ".tar.gz"
    ext = name.rsplit(".", 1)[-1]
    return ext if ext == "AppImage" else "." + ext


def size_text(size):
    """A size in bytes as the page shows it, in decimal megabytes: 13.9 MB, 950 MB."""
    mb = size / 1e6
    if mb < 0.1:
        return f"{max(1, round(size / 1e3))} kB"
    return f"{mb:.1f} MB" if mb < 100 else f"{round(mb)} MB"


def with_size(text, a):
    if a.get("size"):
        text = f"{text}, {size_text(a['size'])}"
    if a.get("version"):
        text = f"{text}, {a['version']}"
    return text


def release_sizes(tag):
    """The size in bytes of each asset of the release TAG, by name, from `gh` (which also sees
    a draft release when it is logged in as the owner)."""
    cmd = ["gh", "release", "view", tag, "--repo", REPO.split("github.com/")[1], "--json",
           "assets"]
    try:
        out = subprocess.run(cmd, check=True, capture_output=True, text=True).stdout
    except (OSError, subprocess.CalledProcessError) as e:
        sys.exit(f"cannot read release {tag} with gh: {getattr(e, 'stderr', '') or e}")
    return {x["name"]: x["size"] for x in json.loads(out)["assets"]}


def release_assets(tag):
    """The release TAG's assets, name, size and the fetch all in one `gh` call (which also
    sees a draft release when it is logged in as the owner)."""
    cmd = ["gh", "release", "view", tag, "--repo", REPO.split("github.com/")[1], "--json",
           "assets"]
    try:
        out = subprocess.run(cmd, check=True, capture_output=True, text=True).stdout
    except (OSError, subprocess.CalledProcessError) as e:
        sys.exit(f"cannot read release {tag} with gh: {getattr(e, 'stderr', '') or e}")
    return json.loads(out)["assets"]


def rolling_version_items(all_assets):
    """The fork's rolling release (standalone-latest, refreshed by every push) carries plain
    packages named Rebirth-<v>-<triple>.tar.gz/.zip, one batch per push. The page's downloads
    are the newest package per platform, and the version is the newest one they carry. Each
    asset keeps its own version, shown next to its size, because one push's batch may be
    newer than another platform's."""
    newest = {}
    for x in all_assets:
        m = re.fullmatch(r"Rebirth-(\d{4}\.\d{4}\.\d{4})-(.+?)\.(tar\.gz|zip)", x["name"])
        if m:
            v, triple, ext = m.groups()
            if triple not in newest or v > newest[triple][0]:
                newest[triple] = (v, x["name"], ext)
    if not newest:
        sys.exit("the rolling release has no Rebirth-* packages")
    version = max(v for v, _, _ in newest.values())
    out = []
    for triple, os_, arch, label, note, aid, roles in (
            (MAC["arm64"], "mac", "arm64", MAC_LABEL["arm64"], "standalone, .tar.gz",
             "mac-arm64-tar", ["app", "archive"]),
            (MAC["x64"], "mac", "x64", MAC_LABEL["x64"], "standalone, .tar.gz",
             "mac-x64-tar", ["app", "archive"]),
            (WIN["x64"], "windows", "x64", ARCH_LABEL["x64"], "portable archive, .zip",
             "windows-x64-zip", ["app", "plugin", "archive"]),
            (WIN["arm64"], "windows", "arm64", ARCH_LABEL["arm64"], "portable archive, .zip",
             "windows-arm64-zip", ["app", "plugin", "archive"]),
            (LIN["x64"], "linux", "x64", ARCH_LABEL["x64"], "standalone, .tar.gz",
             "linux-x64-tar", ["app", "archive"]),
            (LIN["arm64"], "linux", "arm64", ARCH_LABEL["arm64"], "standalone, .tar.gz",
             "linux-arm64-tar", ["app", "archive"])):
        if triple in newest:
            out.append(asset(aid, os_, arch, roles, label, note, newest[triple][1],
                             newest[triple][0]))
    return version, out


def os_icon(os_):
    """The system's mark (a symbol of index.html), or the same space left empty."""
    use = f'<use href="#i-{os_}"/>' if os_ else ""
    return f'<svg class="osi" aria-hidden="true" width="16" height="16">{use}</svg>'


def rows(items, tag):
    """Every asset of the release, by system (macOS, Windows, Linux), each with its mark."""
    order = {"mac": 0, "windows": 1, "linux": 2, None: 3}
    h = []
    for a in sorted(items, key=lambda a: order[a["os"]]):
        h.append(
            f'<li>{os_icon(a["os"])}<a class="dl" href="{html.escape(link(tag, a))}">'
            f'{html.escape(a["label"])}</a> '
            f'<span class="note">{html.escape(with_size(a["note"], a))}</span></li>')
    return "\n".join(h)


ICON = '<svg class="ico" aria-hidden="true" width="16" height="16"><use href="#i-download"/></svg>'


def button_html(href, text, detail, attrs=""):
    """A download button: what it is, and under it the file's format and size."""
    return (f'<a class="button" href="{html.escape(href)}"{attrs}>{ICON}<span class="bl">'
            f'<span class="bt">{html.escape(text)}</span>'
            f'<span class="bs">{html.escape(detail)}</span></span></a>')


def button(tag, a, text):
    return button_html(link(tag, a), text, with_size(file_format(a["name"]), a),
                       f' data-os="{a["os"]}" data-kind="{a["id"].split("-")[-1]}"')


def panels(tag, items):
    """One panel per system, a button for every package the release carries. A universal
    package (one file for both architectures) gets a single group, never one button per
    architecture pointing at the same file; per-arch packages keep their arch groups (the
    rolling release has plain archives, not installers; a system without any package has
    no panel)."""
    by = {a["id"]: a for a in items}
    h = []
    for os_, title, archs, arch_label in (
            ("mac", "macOS", ("arm64", "x64"), MAC_LABEL),
            ("windows", "Windows", ("x64", "arm64"), ARCH_LABEL),
            ("linux", "Linux", ("x64", "arm64"), ARCH_LABEL)):
        if os_ == "mac":
            universal = ("mac-universal-dmg", "Standalone and plugins (universal)",
                         "Intel and Apple silicon")
            candidates = lambda arch: [(f"mac-{arch}-dmg", "Standalone and plugins"),
                                       (f"mac-{arch}-tar", "Standalone")]
        elif os_ == "windows":
            universal = ("windows-universal-setup", "Standalone and plugins (universal)",
                         "x64 and ARM64")
            candidates = lambda arch: [(f"windows-{arch}-setup", "Standalone and plugins"),
                                       (f"windows-{arch}-zip", "Standalone"),
                                       (f"windows-{arch}-tar", "Standalone")]
        else:
            universal = ("linux-universal", "Standalone (universal)", "x64 and ARM64")
            candidates = lambda arch: [(f"linux-{arch}-appimage", "Standalone"),
                                       (f"linux-{arch}-tar", "Standalone")]
        cells = []
        if universal[0] in by:
            cells.append(("universal", universal[2], (by[universal[0]], universal[1])))
        else:
            for arch in archs:
                cell = next(((by[i], text) for i, text in candidates(arch) if i in by), None)
                if cell:
                    cells.append((arch, arch_label[arch], cell))
        if not cells:
            continue
        h.append(f'<div class="os" id="os-{os_}" data-os="{os_}"><h3>{os_icon(os_)}{title}</h3>')
        for arch, heading, (a, text) in cells:
            h.append(f'<div class="arch" data-arch="{arch}"><h4>{heading}</h4><p>')
            h.append(button(tag, a, text))
            h.append("</p></div>")
        h.append("</div>")
    return "\n".join(h)


def json_ld(tag, version):
    """The page's subject for search engines: a schema.org SoftwareApplication."""
    data = {
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "Reborn 338",
        "description": DESCRIPTION,
        "url": SITE_URL,
        "image": SITE_URL + "img/og.jpg",
        "applicationCategory": "MultimediaApplication",
        "operatingSystem": "macOS, Windows, Linux",
        "softwareVersion": version,
        "downloadUrl": f"{REPO}/releases/tag/{tag}",
        "license": "https://www.gnu.org/licenses/gpl-3.0.html",
        "isAccessibleForFree": True,
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
    }
    # "</" cannot end the script element early
    return json.dumps(data, indent=1).replace("</", "<\\/")


def sitemap():
    return ('<?xml version="1.0" encoding="UTF-8"?>\n'
            '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
            f"  <url><loc>{SITE_URL}</loc></url>\n</urlset>\n")


def render(template, tag, sizes=None):
    """The page for the release TAG. `sizes` (name to bytes, release_sizes) puts each file's
    size on its button; every download of the page must then be in it."""
    if tag == "standalone-latest":
        version, items = rolling_version_items(release_assets(tag))
    else:
        version = tag[1:]
        items = assets(version)
    if sizes is not None:
        missing = [a["name"] for a in items if a["name"] not in sizes]
        if missing:
            sys.exit(f"release {tag} lacks {len(missing)} asset(s): {', '.join(missing[:3])}")
        for a in items:
            a["size"] = sizes[a["name"]]
    subst = {
        "TAG": tag, "VERSION": version, "REPO": REPO,
        "SONGS_BUTTON": button_html(SONGS_ZIP, "Song collection", SONGS_DETAIL),
        "MODS_BUTTON": button_html(MODS_ZIP, "Mod collection", MODS_DETAIL),
        "RELEASE_URL": f"{REPO}/releases/tag/{tag}",
        "SITE_URL": SITE_URL, "DESCRIPTION": html.escape(DESCRIPTION),
        "JSON_LD": json_ld(tag, version),
        "PANELS": panels(tag, items), "ALL_LIST": rows(items, tag),
    }
    return re.sub(r"\{\{([A-Z_]+)\}\}", lambda m: subst[m.group(1)], template), items


def check_urls(urls):
    bad = []
    for u in urls:
        req = urllib.request.Request(u, method="HEAD")
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                status = r.status
        except urllib.error.HTTPError as e:
            status = e.code
        except OSError as e:
            status = str(e)
        print(f"HEAD {status} {u}")
        if status != 200:
            bad.append(u)
    return bad


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--tag", required=True,
                help="the release tag, v<YYYY.MMDD.HHMM> or standalone-latest")
    ap.add_argument("--out", required=True, help="the output folder (emptied first)")
    ap.add_argument("--check-urls", action="store_true", help="HEAD every download link")
    ap.add_argument("--release-sizes", action="store_true",
                    help="read the release with gh: put each file's size on its button and "
                         "fail when the release lacks a file the page links")
    ap.add_argument("--web", help="the web app's build, copied to OUT/web/ (task-175)")
    ap.add_argument("--live",
                    help="the Live PA web app's build, copied to OUT/live/ "
                         "(scripts/build-live-web.sh)")
    a = ap.parse_args(argv)
    if not re.fullmatch(r"v\d{4}\.\d{4}\.\d{4}|standalone-latest", a.tag):
        sys.exit(f"not a release tag: {a.tag}")
    src = os.path.join(ROOT, "site")
    with open(os.path.join(src, "index.html"), encoding="utf-8") as f:
        page, items = render(f.read(), a.tag, release_sizes(a.tag) if a.release_sizes else None)
    if a.check_urls:
        bad = check_urls([link(a.tag, x) for x in items] + [SONGS_ZIP, MODS_ZIP])
        if bad:
            sys.exit(f"{len(bad)} link(s) do not resolve (is the release published, with its "
                     f"assets?): {', '.join(bad[:3])}")
    if os.path.isdir(a.out):
        shutil.rmtree(a.out)
    os.makedirs(a.out)
    for name in ("style.css", "app.js", "detect.js"):
        shutil.copy(os.path.join(src, name), a.out)
    for folder in ("img", "fonts"):
        shutil.copytree(os.path.join(src, folder), os.path.join(a.out, folder))
    # the JSON Schemas of the song and pattern documents, at the URLs their "$schema" names
    # (task-319, docs/song_json.md)
    shutil.copytree(os.path.join(ROOT, "schema"), os.path.join(a.out, "schema"))
    with open(os.path.join(a.out, "index.html"), "w", encoding="utf-8") as f:
        f.write(page)
    with open(os.path.join(a.out, "sitemap.xml"), "w", encoding="utf-8") as f:
        f.write(sitemap())
    open(os.path.join(a.out, ".nojekyll"), "w").close()
    if a.web:
        shutil.copytree(a.web, os.path.join(a.out, "web"))
        # the old per-machine pages (/web-303/, /web-909/, /web-707/) are gone
        # since the skins were unified into the modern one: redirect them to the
        # web app so old bookmarks keep working (Elton, 2026-12-07)
        redirect = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Reborn 338</title>
<meta http-equiv="refresh" content="0; url=../web/">
<link rel="canonical" href="../web/">
</head>
<body>
<p>This page moved to <a href="../web/">the Reborn 338 web app</a>.</p>
</body>
</html>
"""
        for old in ("web-303", "web-909", "web-707"):
            folder = os.path.join(a.out, old)
            os.makedirs(folder)
            with open(os.path.join(folder, "index.html"), "w", encoding="utf-8") as f:
                f.write(redirect)
    if a.live:
        shutil.copytree(a.live, os.path.join(a.out, "live"))
        # the old DJ app's route (/live-pa/) is gone (D-LIVE-1): redirect
        # it to the Live PA, so old bookmarks keep working
        redirect = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Reborn 338</title>
<meta http-equiv="refresh" content="0; url=../live/">
<link rel="canonical" href="../live/">
</head>
<body>
<p>This page moved to <a href="../live/">the Live PA</a>.</p>
</body>
</html>
"""
        folder = os.path.join(a.out, "live-pa")
        os.makedirs(folder)
        with open(os.path.join(folder, "index.html"), "w", encoding="utf-8") as f:
            f.write(redirect)
    print(f"built {a.out} for {a.tag}: {len(items)} release assets linked")


if __name__ == "__main__":
    main()
