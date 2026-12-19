import test from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';
import { mkdtemp, rm, access, readFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { privateAddress, publicUrl, browse } from './browser.mjs';

test('public URL boundary rejects local addresses and other protocols',async()=>{
  for(const ip of ['127.0.0.1','10.0.0.1','172.16.1.1','192.168.1.1','169.254.169.254','::1','fc00::1','::ffff:127.0.0.1']) assert.equal(privateAddress(ip),true,ip);
  assert.equal(privateAddress('8.8.8.8'),false);
  for(const url of ['file:///etc/passwd','http://127.0.0.1','http://[::1]','https://user:pass@example.com','http://example.com:8888']) await assert.rejects(publicUrl(url));
});

test('a missing browser reports its launch error without waiting for a CDP timeout', {timeout:5000}, async()=>{
  const profile = await mkdtemp(join(tmpdir(), 'agentyou-browser-missing-'));
  try {
    await assert.rejects(browse({chrome:join(profile, 'absent'),profile}), /ENOENT/);
  } finally {
    await rm(profile,{recursive:true,force:true});
  }
});

async function withBrowser(t,serve,run){
  const chrome=process.env.YOURSELF_CHROMIUM || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
  try{await access(chrome);}catch{t.skip('Install Chrome/Chromium or set YOURSELF_CHROMIUM');return;}
  const server=http.createServer(serve);
  await new Promise(r=>server.listen(0,'127.0.0.1',r));
  const profile=await mkdtemp(join(tmpdir(),'agentyou-browser-test-'));
  try{
    await run({chrome,profile,allow_private:true}, `http://127.0.0.1:${server.address().port}`);
  }finally{
    await new Promise(r=>server.close(r));
    await rm(profile,{recursive:true,force:true,maxRetries:4,retryDelay:100});
  }
}

test('Chromium renders and organizes several fresh source pages', {timeout:60000},async t=>{
  await withBrowser(t,(req,res)=>{
    res.setHeader('content-type','text/html');
    if(req.url==='/search') res.end('<title>Fixture search</title><a href="/first">First result</a><a href="/second">Second result</a><a href="/first">Duplicate result</a>');
    else if(req.url==='/first') res.end('<title>Old title</title><nav>Remove nav</nav><main>First source evidence<script>document.title="Rendered first"</script></main>');
    else if(req.url==='/second') res.end('<title>Second source</title><article>Second source evidence</article>');
    else {res.statusCode=404;res.end('Missing');}
  },async (browser,origin)=>{
    const result=await browse({...browser,query:'fixture',search_url:`${origin}/search`,max_results:3});
    assert.equal(result.success,true,JSON.stringify(result));
    assert.equal(result.pages.length,2);
    assert.equal(result.pages[0].title,'Rendered first');
    assert.equal(result.pages[0].text,'First source evidence');
    assert.equal(result.pages[1].title,'Second source');
    assert.equal(result.pages[1].text,'Second source evidence');
    assert.ok(result.pages.every(p=>p.url.startsWith('http://127.0.0.1:')));
  });
});

test('a new note can surface a related note from before the fork', {timeout:60000},async t=>{
  const app=await readFile(new URL('../web/app.js',import.meta.url));
  const html=await readFile(new URL('../web/index.html',import.meta.url),'utf8');
  const fixture=html.replace('</head>',`<script>
    const earlier={id:'old',kind:'user_note',source:'实例快照',content:'小林周六来接我去换书会',created_at:1};
    const update={id:'new',kind:'user_note',content:'换书会改到周日了',created_at:2};
    const state={memories:[update,earlier],messages:[],settings:{guards:{}},jobs:[],execution_goals:[],usage:{tokens:0}};
    window.fetch=async path=>Response.json(path==='/api/state'?state:
      path==='/api/memories/search'?{items:[update,earlier]}:{runs:[],config:{}});
  </script></head>`);
  await withBrowser(t,(req,res)=>{
    if(req.url==='/')res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'}).end(fixture);
    else if(req.url==='/app.js')res.writeHead(200,{'Content-Type':'text/javascript; charset=utf-8'}).end(app);
    else res.writeHead(204).end();
  },async (browser,origin)=>{
    const {page}=await browse({...browser,url:origin});
    assert.match(page.text,/分身前的记录.*小林周六来接我去换书会.*和最新近况有相同字词/);
    assert.match(page.text,/你记下的近况.*换书会改到周日了/);
  });
});
