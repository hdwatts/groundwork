s=open('index.html').read();p=open('../PLAN.md').read()
assert '</script' not in p.lower() and '<!--' not in p
s=s.replace('<link rel="stylesheet" href="style.css">','<style>\n'+open('style.css').read()+open('prod.css').read()+'</style>')
a=open('app.js').read().replace('/*PROD*/',open('prod.js').read())
a+="""{const md=document.getElementById('md').textContent,doc=document.getElementById('doc');if(window.marked){doc.innerHTML=marked.parse(md);doc.querySelectorAll('table').forEach(x=>{const w=document.createElement('div');w.className='scroll';x.replaceWith(w);w.append(x)})}else{const x=document.createElement('pre');x.textContent=md;doc.replaceChildren(x)}}"""
s=s.replace('<script src="app.js"></script>','<script type="text/plain" id="md">'+p+'</script>\n<script>\n'+a+'</script>')
open('dist/index.html','w').write(s);open('dist/check.js','w').write(a);print(len(s))
