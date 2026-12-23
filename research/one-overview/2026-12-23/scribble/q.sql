SELECT '# Data and knowledge' || chr(10) || chr(10) || 'Tools that keep what we know. Everything here stands on argenv.' || chr(10) AS md
UNION ALL SELECT '| Tool | What it is for |' || chr(10) || '|---|---|' || chr(10) || (SELECT string_agg(format('| [{}]({}) | {} |', id, home, line), chr(10)) FROM read_json('things.json'))
UNION ALL SELECT chr(10) || '```mermaid' || chr(10) || 'flowchart TD' || chr(10) || (SELECT string_agg(format('  {} -->|{}| {}', "from", kind, "to"), chr(10)) FROM read_json('rel.json')) || chr(10) || '```';
