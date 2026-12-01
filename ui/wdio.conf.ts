import path from 'node:path';
import { spawn, type ChildProcess } from 'node:child_process';

let tauriDriver: ChildProcess | undefined;

export const config = {
  specs: ['./e2e/**/*.e2e.ts'],
  maxInstances: 1,
  hostname: '127.0.0.1',
  port: 4444,
  capabilities: [
    {
      maxInstances: 1,
      'tauri:options': {
        application: path.resolve(
          import.meta.dirname,
          '../target/release/snapvault-app.exe'
        )
      }
    }
  ],
  framework: 'mocha',
  mochaOpts: {
    ui: 'bdd',
    timeout: 60000
  },
  onPrepare: () => {
    tauriDriver = spawn('tauri-driver', [], { stdio: [null, process.stdout, process.stderr] });
  },
  onComplete: () => {
    tauriDriver?.kill();
  }
};
