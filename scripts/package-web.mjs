import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const site = path.join(root, 'browser-preview/web');
const glue = fs.readFileSync(path.join(site, 'pkg/flex_tft.js'), 'utf8');
const wasm = fs.readFileSync(path.join(site, 'pkg/flex_tft_bg.wasm')).toString('base64');
const boot = fs.readFileSync(path.join(site, 'app.js'), 'utf8').replace("new URL('pkg/flex_tft_bg.wasm', location.href)", `Uint8Array.from(atob('${wasm}'), c => c.charCodeAt(0))`);
const escapeScript = text => text.replace(/<\/script/gi, '<\\/script');
const html = fs.readFileSync(path.join(site, 'index.html'), 'utf8')
 .replace('<script src="pkg/flex_tft.js"></script>', () => `<script>${escapeScript(glue)}</script>`)
 .replace('<script src="app.js"></script>', () => `<script>${escapeScript(boot)}</script>`);
fs.mkdirSync(path.join(root,'dist'),{recursive:true});
fs.writeFileSync(path.join(root,'dist/FlexTFT-browser.html'),html);
fs.copyFileSync(path.join(root,'assets/DejaVuSans-LICENSE.txt'),path.join(site,'DejaVuSans-LICENSE.txt'));
console.log('Standalone browser app: dist/FlexTFT-browser.html');
