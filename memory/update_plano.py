#!/usr/bin/env python3
"""Atualizador automático do plano sequencial (memory/plano-sequencial.md).

Lê a verdade do terreno — merges no main, runs do Pages no GitHub — e
atualiza os status dos itens numerados da fila. Regras:

- Só marca um item como CONCLUÍDO quando há as três evidências juntas:
  (1) um merge SHA citado no texto do item que é ancestral de origin/main,
  (2) um run do workflow pages.yml com conclusion=success no MESMO SHA,
  (3) a frase "Verificação ao vivo OK" no texto do item.
- O resto fica como está. O atualizador NUNCA apaga texto manual e NUNCA
  inventa status: item marcado CONCLUÍDO sem evidência vira DIVERGÊNCIA no
  relatório (e não é alterado); item sem as três evidências não muda.
- Sempre reescreve a linha "Última atualização automática:" no cabeçalho
  (data/hora, main HEAD, contagem de itens verificados/concluídos e
  divergências).

Uso (a partir da raiz do repo):
    python3 memory/update_plano.py [--dry-run] [--plan PATH] [--repo PATH]

Rodar após cada merge e antes de qualquer relatório de status.
Só stdlib; precisa de git e gh no PATH e de rede para o gh.
Saída: 0 = ok (nada ou só atualizações aplicadas); 2 = divergências
encontradas (ver o relatório); 1 = erro (git/gh indisponível).
"""

import argparse
import re
import subprocess
import sys
from datetime import datetime

ITEM_RE = re.compile(
    r"^(?P<num>\d+[a-z]?)\.\s+\*\*(?P<title>.+?)\*\*\s+—\s+(?P<status>.+?)(?=\.\s|\.$|$)",
    re.MULTILINE,
)
FILA_RE = re.compile(r"^## A fila \(ordem\)", re.MULTILINE)
HEADING_RE = re.compile(r"^## ", re.MULTILINE)
# "merge `abc1234`" e "mergeado no main como `abc1234`".
MERGE_SHA_RE = re.compile(r"merge[a-z]*\s+(?:no main como\s+)?`([0-9a-f]{7,40})`", re.IGNORECASE)
HEADER_RE = re.compile(r"^Última atualização automática:.*$", re.MULTILINE)
LIVE_OK = "Verificação ao vivo OK"


def is_done(status):
    """CONCLUÍDO, com ou sem o parêntese de data (ex.: 'CONCLUÍDO (22:42)')."""
    return status == "CONCLUÍDO" or status.startswith("CONCLUÍDO ") or status.startswith("CONCLUÍDO(")


def run(cmd, cwd, check=False):
    r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=120)
    if check and r.returncode != 0:
        raise RuntimeError(f"comando falhou ({r.returncode}): {' '.join(cmd)}\n{r.stderr.strip()}")
    return r


def repo_root(repo_arg):
    if repo_arg:
        return repo_arg
    r = run(["git", "rev-parse", "--show-toplevel"], cwd=".")
    if r.returncode != 0:
        raise RuntimeError("não estou dentro de um repo git (use --repo)")
    return r.stdout.strip()


def full_sha(short, root):
    r = run(["git", "rev-parse", "--verify", f"{short}^{{commit}}"], cwd=root)
    return r.stdout.strip() if r.returncode == 0 else None


def is_ancestor(sha, root):
    return run(["git", "merge-base", "--is-ancestor", sha, "origin/main"], cwd=root).returncode == 0


def pages_success_map(root):
    """headSha (completo) -> True para runs pages.yml com conclusion=success."""
    import json

    r = run(
        ["gh", "run", "list", "--workflow", "pages.yml", "--limit", "50",
         "--json", "headSha,conclusion"],
        cwd=root,
    )
    if r.returncode != 0:
        raise RuntimeError(f"gh run list falhou:\n{r.stderr.strip()}")
    out = {}
    for run_ in json.loads(r.stdout or "[]"):
        if run_.get("conclusion") == "success":
            out[run_["headSha"]] = True
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dry-run", action="store_true",
                    help="mostra o que mudaria sem escrever nada")
    ap.add_argument("--plan", default="memory/plano-sequencial.md",
                    help="caminho do plano (relativo à raiz do repo)")
    ap.add_argument("--repo", default=None, help="raiz do repo (padrão: git)")
    args = ap.parse_args()

    try:
        root = repo_root(args.repo)
        run(["git", "fetch", "origin", "main", "--quiet"], cwd=root)
    except RuntimeError as e:
        print(f"ERRO: {e}", file=sys.stderr)
        return 1

    plan_path = args.plan if args.plan.startswith("/") else f"{root}/{args.plan}"
    try:
        text = open(plan_path, encoding="utf-8").read()
    except OSError as e:
        print(f"ERRO: não consegui ler o plano: {e}", file=sys.stderr)
        return 1

    try:
        pages_ok = pages_success_map(root)
        main_head = run(["git", "rev-parse", "--short", "origin/main"],
                        cwd=root, check=True).stdout.strip()
    except RuntimeError as e:
        print(f"ERRO: {e}", file=sys.stderr)
        return 1

    fila = FILA_RE.search(text)
    fila_start = fila.start() if fila else 0
    items = [m for m in ITEM_RE.finditer(text) if m.start() >= fila_start]
    changes, divergences, ok = [], [], []
    new_text = text
    # Editar de trás para frente para não deslocar os offsets.
    for idx in range(len(items) - 1, -1, -1):
        m = items[idx]
        num, title = m.group("num"), m.group("title")
        status = m.group("status").strip()
        # O corpo do item vai até o próximo item ou o próximo título ##.
        next_item = items[idx + 1].start() if idx + 1 < len(items) else len(text)
        next_heading = HEADING_RE.search(text, m.start())
        body_end = min(next_item, next_heading.start() if next_heading else len(text))
        body = text[m.start():body_end]
        merges = MERGE_SHA_RE.findall(body)
        evidence = {"merge_no_main": False, "deploy_pages": False, "ao_vivo_ok": LIVE_OK in body}
        if merges:
            full = full_sha(merges[-1], root)
            if full:
                evidence["merge_no_main"] = is_ancestor(full, root)
                evidence["deploy_pages"] = pages_ok.get(full, False)
        has_all = all(evidence.values())
        if is_done(status):
            if has_all:
                ok.append(num)
            else:
                missing = [k for k, v in evidence.items() if not v]
                divergences.append(f"item {num} ({title}): CONCLUÍDO sem evidência — falta: {', '.join(missing)}")
        elif has_all:
            # Troca só o status inicial; o parêntese (data/frente) fica.
            paren = status.find("(")
            new_status = "CONCLUÍDO " + status[paren:] if paren > 0 else "CONCLUÍDO"
            changes.append(f"item {num} ({title}): {status} -> {new_status}")
            if not args.dry_run:
                s, e = m.span("status")
                new_text = new_text[:s] + new_status + new_text[e:]

    now = datetime.now().strftime("%Y-%m-%d %H:%M")
    header = (f"Última atualização automática: {now} (main {main_head}, "
              f"{len(items)} itens verificados, {len(ok)} concluídos com evidência, "
              f"{len(changes)} atualizados, {len(divergences)} divergências)")
    if HEADER_RE.search(new_text):
        new_text = HEADER_RE.sub(header, new_text, count=1)
    else:
        print("AVISO: linha 'Última atualização automática:' não encontrada — cabeçalho não atualizado")

    print(f"Plano: {args.plan} | main: {main_head} | itens: {len(items)}")
    for c in changes:
        print(f"  ATUALIZAR: {c}")
    for d in divergences:
        print(f"  DIVERGÊNCIA: {d}")
    if not changes and not divergences:
        print("  Nada a mudar nos itens (só o cabeçalho).")
    print(f"  Cabeçalho: {header}")

    if args.dry_run:
        print("  (dry-run: nada foi escrito)")
        return 2 if divergences else 0
    if new_text != text:
        open(plan_path, "w", encoding="utf-8").write(new_text)
        print("  Arquivo atualizado.")
    return 2 if divergences else 0


if __name__ == "__main__":
    sys.exit(main())
