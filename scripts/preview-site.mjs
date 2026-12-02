// Local bridge for QA of the exact Worker artifact.
import http from 'node:http';
import fs from 'node:fs/promises';
const source=await fs.readFile(new URL('../browser-preview/dist/server/index.js',import.meta.url),'utf8');
const worker=(await import('data:text/javascript;base64,'+Buffer.from(source).toString('base64'))).default;
const server=http.createServer(async(req,res)=>{
 try{
  const request=new Request('http://127.0.0.1:8765'+req.url,{method:req.method,headers:req.headers});
  const response=await worker.fetch(request,{}, {waitUntil:p=>p.catch(console.error)});
  res.writeHead(response.status,Object.fromEntries(response.headers));
  res.end(Buffer.from(await response.arrayBuffer()));
 }catch(e){console.error(e);res.writeHead(500);res.end('Preview failed');}
});
server.listen(8765,'127.0.0.1',()=>console.log('http://127.0.0.1:8765'));
