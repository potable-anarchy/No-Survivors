import type { Plugin } from 'vite';
import { randomUUID } from 'node:crypto';
import { renameSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { parseLevel } from '../src/utils/LevelParser';

export function saveLevelPlugin(): Plugin {
  return {
    name: 'save-level',
    configureServer(server) {
      server.middlewares.use('/api/save-level', (req, res) => {
        if (req.method !== 'POST') {
          res.statusCode = 405;
          res.end('Method not allowed');
          return;
        }

        let body = '';
        req.setEncoding('utf8');
        req.on('data', chunk => { body += chunk; });
        req.on('end', () => {
          let name: string;
          let contents: string;
          try {
            const request = JSON.parse(body);
            const data = parseLevel(request.data);
            name = request.name;
            if (typeof name !== 'string' || !/^[\w -]+$/.test(name) || name !== data.name) {
              throw new Error('Save name must match the loaded level');
            }
            contents = JSON.stringify(data);
          } catch (err) {
            res.statusCode = 400;
            res.end(String(err));
            return;
          }

          const target = resolve(server.config.publicDir, 'assets', 'levels', name + '.json');
          const temp = target + '.' + randomUUID() + '.tmp';
          try {
            writeFileSync(temp, contents);
            renameSync(temp, target);
            res.setHeader('Content-Type', 'application/json');
            res.end(JSON.stringify({ ok: true }));
          } catch (err) {
            rmSync(temp, { force: true });
            res.statusCode = 500;
            res.end(String(err));
          }
        });
      });
    },
  };
}
