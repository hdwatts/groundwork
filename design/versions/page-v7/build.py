import re
s=open('index.html').read()
p=open('../PLAN.md').read()
assert '</script' not in p.lower() and '<!--' not in p
s=s.replace('<div id="more"></div>',open('more.html').read()+'<script type="text/plain" id="md">'+p+'</script>')
s=s.replace('<link rel="stylesheet" href="style.css">','<style>\n'+open('style.css').read()+'</style>')
s=s.replace('<script src="app.js"></script>','<script>\n'+open('app.js').read()+open('page.js').read()+'</script>')
open('dist/index.html','w').write(s);print(len(s))
