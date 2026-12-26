"""Fabrique « Mes notices 3D - Windows.zip » : installateur, extension Claude et guide.
Usage : tout_en_un.py <installateur.exe> <dossier release Windows> <programme lançable ici> <sortie.zip>"""
import io, json, os, re, subprocess, sys, tempfile, zipfile
inst, rel, prog, sortie = sys.argv[1:5]
ICI = os.path.dirname(os.path.abspath(__file__)); APP = os.path.join(ICI, '..', 'app')
version = json.load(open(APP + '/src-tauri/tauri.conf.json'))['version']
# la liste des outils vient du programme lui-même
msg = [{"jsonrpc": "2.0", "id": 1, "method": "tools/list"}]
r = subprocess.run([prog, '--mcp'], input='\n'.join(map(json.dumps, msg)) + '\n', capture_output=True, text=True, env={**os.environ, 'NOTICES_DONNEES': tempfile.mkdtemp()})
outils = json.loads(r.stdout.splitlines()[0])['result']['tools']
nom = 'mes-notices-3d.exe'
fiche = {"manifest_version": "0.3", "name": "mes-notices-3d", "display_name": "Mes notices 3D", "version": version,
    "description": "Transforme une notice papier de briques en notice 3D, avec l'application Mes notices 3D.", "author": {"name": "Mes notices 3D"}, "icon": "icon.png",
    "server": {"type": "binary", "entry_point": f"server/{nom}", "mcp_config": {"command": "${__dirname}/server/" + nom, "args": ["--mcp"], "env": {}}},
    "compatibility": {"platforms": ["win32"]}, "tools": [{"name": o["name"], "description": o["description"]} for o in outils], "prompts_generated": True}
b = io.BytesIO()
with zipfile.ZipFile(b, 'w', zipfile.ZIP_DEFLATED) as z:
    z.writestr('manifest.json', json.dumps(fiche, ensure_ascii=False, indent=1)); z.write(APP + '/src-tauri/icons/icon.png', 'icon.png')
    z.write(f'{rel}/{nom}', f'server/{nom}'); z.write(f'{rel}/WebView2Loader.dll', 'server/WebView2Loader.dll')
# le guide reprend les dessins de l'application
js = open(APP + '/dist/modules/ia.js').read()
des = lambda k: re.sub(r"\\'", "'", re.search(r"(?:^ |DES\.)" + k + r"\s*[:=]\s*'((?:[^'\\]|\\.)*)'", js, re.M).group(1))
guide = open(ICI + '/guide.html').read()
for k in ('installer', 'reglages', 'choisir'): guide = guide.replace('{{%s}}' % k, des(k))
guide = guide.replace('{{version}}', version).replace('Mes notices 3D pour Claude</text>', '2 - Brancher Claude</text>')
assert '{{' not in guide
with zipfile.ZipFile(sortie, 'w', zipfile.ZIP_DEFLATED) as z:
    d = 'Mes notices 3D/'
    z.writestr(d + 'Commencer ici.html', guide); z.write(inst, d + '1 - Installer Mes notices 3D.exe'); z.writestr(d + '2 - Brancher Claude.mcpb', b.getvalue())
print(sortie, os.path.getsize(sortie) // 1024, 'Ko', len(outils), 'outils')
