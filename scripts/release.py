#!/usr/bin/env python3
"""Validate and create a local DateVer release tag; never push or deploy."""
import datetime
import pathlib
import subprocess
import tomllib


def git(*args):
    return subprocess.check_output(['git', *args], text=True).strip()

if git('status', '--porcelain'):
    raise SystemExit('Commit reviewed changes before releasing.')
if git('branch', '--show-current') != 'main':
    raise SystemExit('Release from main after merging the reviewed feature branch.')
version = tomllib.loads(pathlib.Path('Cargo.toml').read_text())['package']['version']
today = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%d')
if not version.startswith(today + '.0.'):
    raise SystemExit(f'Set Cargo.toml and Cargo.lock to {today}.0.N before releasing.')
subprocess.run(['make', 'check'], check=True)
subprocess.run(['make', 'build'], check=True)
subprocess.run(['git', 'tag', '-a', 'v' + version, '-m', 'High Inference ' + version], check=True)
print(f'Created local v{version}. Nothing pushed or deployed.')
