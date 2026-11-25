"""Package compiled Vite entrypoints using the installed Electron runtime."""
import json, pathlib, plistlib, shutil, subprocess
root = pathlib.Path(__file__).resolve().parents[1]
app = root / 'out' / 'VIA Local.app'
if app.exists(): shutil.rmtree(app)
app.parent.mkdir(exist_ok=True)
subprocess.run(['ditto', str(root/'node_modules/electron/dist/Electron.app'), str(app)], check=True)
resources=app/'Contents/Resources'
(resources/'default_app.asar').unlink(missing_ok=True)
code=resources/'app'
code.mkdir(exist_ok=True)
shutil.copytree(root/'.vite/build', code/'build', dirs_exist_ok=True)
(code/'package.json').write_text(json.dumps({'name':'via-local','productName':'VIA Local','version':'1.0.0','main':'build/main.js'}))
shutil.copytree(root/'public', resources/'public', dirs_exist_ok=True)
shutil.copy(root/'src/icon.icns', resources/'via.icns')
plist=app/'Contents/Info.plist'
with plist.open('rb') as f: info=plistlib.load(f)
info.update(CFBundleName='VIA Local',CFBundleDisplayName='VIA Local',CFBundleIdentifier='local.via.desktop',CFBundleVersion='1.0.0',CFBundleShortVersionString='1.0.0',CFBundleIconFile='via.icns')
with plist.open('wb') as f: plistlib.dump(info,f)
subprocess.run(['codesign','--force','--deep','--sign','-',str(app)],check=True)
print(app)
