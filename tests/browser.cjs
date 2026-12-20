const {chromium}=require("playwright"),assert=require("node:assert");
(async()=>{
// Synthetic contract responses. Never connected to deployment.
const http=require('node:http');
const server=http.createServer((req,res)=>{
 const url=new URL(req.url,"http://localhost");

 const a=[1,41],b=[1.4,41];
 if(url.pathname==='/api')return res.end(JSON.stringify({features:[{geometry:{coordinates:url.searchParams.get('q')==='Synthetic A'?a:b}}]}));
 const route=p=>({geometry:{coordinates:[a,p,b]},distance:40000,duration:2700});
 res.end(JSON.stringify({routes:[route([1.2,41.1]),route([1.2,41.1]),route([1.2,40.9])]}));
});
server.listen(18182,'127.0.0.1');server.unref();
const browser=await chromium.launch({executablePath:process.env.CHROMIUM||'/usr/bin/chromium',args:['--enable-unsafe-swiftshader']});
try {
const p=await browser.newPage();
const errors=[];p.on("pageerror",e=>errors.push(e.message));
p.on('console',m=>{if(m.type()==='error')console.log(m.text())});
await p.goto('http://127.0.0.1:18089/?view=classic');
p.setDefaultTimeout(10000);
for(const width of [1440,390,360,768,1280,1920]){
 await p.setViewportSize({width,height:900});
 if([1440,390].includes(width))await p.screenshot({path:require('node:path').join(require('node:os').tmpdir(),'ride-classic-'+width+'.png'),fullPage:true});
 assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'overflow '+width);
}
await p.getByText('Coche',{exact:true}).click();
await p.waitForSelector('.switch button:nth-child(2)[aria-pressed=true]');
await p.locator(".days button").nth(2).click();
await p.waitForSelector(".days button:nth-child(3)[aria-pressed=true]");
await p.locator(".bar select").nth(1).selectOption("14");
await p.waitForFunction(()=>document.querySelector(".hero").innerText.includes("14:00"));
await p.locator('.road').nth(1).click();
await p.waitForSelector('.r1');
await p.locator('h1 button').click();
await p.waitForFunction(()=>document.querySelector('h1').innerText.startsWith('Barcelona'));
for(const locale of ['ca','en','pt','da','fi','es']){
 await p.locator('nav a[href="?view=classic&lang='+locale+'"]').click();
 await p.waitForSelector('html[lang='+locale+']');
}
 await p.waitForLoadState("networkidle");
await p.locator('#plan input').first().fill('Synthetic A');
await p.locator('#plan input').last().fill('Synthetic B');
await p.locator("#plan button").nth(1).click();
await p.waitForSelector('#plan button[aria-pressed=true]');
await p.getByText("Calcular rutas").click();

await p.waitForSelector('.geo canvas');
assert.equal(await p.locator('.choice').count(),2);
await p.locator('.choice').last().click();
await p.evaluate(require('node:fs').readFileSync(require.resolve('axe-core/axe.min.js'),'utf8'));
const issues=await p.evaluate(async()=> (await axe.run()).violations.map(v=>[v.id,v.nodes[0].html.slice(0,150)]));
console.log(issues);assert.equal(issues.length,0);
assert.deepEqual(errors,[]);
await p.evaluate(()=>navigator.serviceWorker.ready.then(()=>true));
await p.reload();
await p.context().setOffline(true);
await p.reload();
await p.getByText(/Sin conexión/).waitFor();
console.log('offline shell OK');
} finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
