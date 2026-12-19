"""Create one offline HTML file for sharing without a web server."""
from pathlib import Path

root = Path(__file__).resolve().parents[1]
site = root / 'site'
page = (site / 'index.html').read_text(encoding='utf-8')
for sheet in ['site', 'demo', 'guide']:
    css = (site / f'{sheet}.css').read_text(encoding='utf-8')
    page = page.replace(f'<link rel="stylesheet" href="{sheet}.css">', f'<style>{css}</style>')
scripts = []
for name in ['demo', 'guide']:
    page = page.replace(f'<script defer src="{name}.js"></script>', '')
    scripts.append((site / f'{name}.js').read_text(encoding='utf-8'))
page = page.replace('</body>', '<script>' + '\n'.join(scripts) + '</script></body>')
out = root / 'target' / 'Glide.html'
out.parent.mkdir(exist_ok=True)
out.write_text(page, encoding='utf-8')
print(out)
