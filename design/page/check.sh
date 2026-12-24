cd "$(dirname "$0")" && python3 build.py && python3 -c "
import re
s=open('dist/index.html').read()
open('/private/tmp/claude-501/s/357465086112/scratchpad/p.js','w').write(re.findall(r'<script>\n(.*?)</script></body>',s,re.S)[0])" && node --check /private/tmp/claude-501/s/357465086112/scratchpad/p.js && echo ok
