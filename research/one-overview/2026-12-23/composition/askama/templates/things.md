| Thing | What it is for | Sort | Its ties |
| --- | --- | --- | --- |
{% for t in things %}| [{{ t.id }}]({{ t.home }}) | {{ t.line }} | {{ t.sort }} | {{ self.ties(t) }} |
{% endfor %}
