#!/usr/bin/env node
/**
 * USB Device Monitor - Unified Startup Script
 * 
 * This script starts all components:
 * 1. MySQL Database (via Docker or local)
 * 2. Rust Backend Service
 * 3. Vue Frontend (Vite dev server)
 * 
 * Usage: npm start
 */

const { spawn } = require('child_process');
const path = require('path');
const fs = require('fs');
const waitOn = require('wait-on');
const concurrently = require('concurrently');

// Load environment variables
require('dotenv').config({ path: path.join(__dirname, '..', '.env') });

const ROOT_DIR = path.join(__dirname, '..');
const BACKEND_DIR = path.join(ROOT_DIR, 'backend');
const FRONTEND_DIR = path.join(ROOT_DIR, 'frontend');

class ServiceManager {
  constructor() {
    this.processes = new Map();
    this.shuttingDown = false;
  }

  log(service, message, type = 'info') {
    const timestamp = new Date().toISOString();
    const prefix = `[${timestamp}] [${service}]`;
    const colors = {
      info: '\x1b[36m',    // cyan
      success: '\x1b[32m', // green
      warn: '\x1b[33m',    // yellow
      error: '\x1b[31m',   // red
      reset: '\x1b[0m',
    };
    console.log(`${colors[type]}${prefix}${colors.reset} ${message}`);
  }

  async checkPrerequisites() {
    this.log('STARTUP', 'Checking prerequisites...');

    // Check Node.js
    try {
      const nodeVersion = require('child_process').execSync('node --version').toString().trim();
      this.log('STARTUP', `Node.js: ${nodeVersion}`, 'success');
    } catch (e) {
      this.log('STARTUP', 'Node.js not found', 'error');
      process.exit(1);
    }

    // Check Rust
    try {
      const rustVersion = require('child_process').execSync('rustc --version').toString().trim();
      this.log('STARTUP', `Rust: ${rustVersion}`, 'success');
    } catch (e) {
      this.log('STARTUP', 'Rust not found. Please install from https://rustup.rs', 'error');
      process.exit(1);
    }

    // Check Cargo
    try {
      require('child_process').execSync('cargo --version');
      this.log('STARTUP', 'Cargo: OK', 'success');
    } catch (e) {
      this.log('STARTUP', 'Cargo not found', 'error');
      process.exit(1);
    }

    // Check MySQL connectivity
    await this.waitForDatabase();
  }

  async waitForDatabase() {
    this.log('STARTUP', 'Waiting for MySQL database...');
    
    const dbHost = process.env.DB_HOST || 'localhost';
    const dbPort = process.env.DB_PORT || '3306';
    
    try {
      await waitOn({
        resources: [`tcp:${dbHost}:${dbPort}`],
        timeout: 30000,
      });
      this.log('STARTUP', 'MySQL database is ready', 'success');
    } catch (e) {
      this.log('STARTUP', 'MySQL not available. Starting with Docker...', 'warn');
      await this.startDatabaseDocker();
    }
  }

  async startDatabaseDocker() {
    this.log('DOCKER', 'Starting MySQL container...');
    
    const dockerCompose = `
version: '3.8'
services:
  mysql:
    image: mysql:8.0
    container_name: usb-monitor-mysql
    environment:
      MYSQL_ROOT_PASSWORD: rootpassword
      MYSQL_DATABASE: usb_monitor
      MYSQL_USER: usb_monitor
      MYSQL_PASSWORD: usb_monitor
    ports:
      - "3306:3306"
    volumes:
      - mysql_data:/var/lib/mysql
    healthcheck:
      test: ["CMD", "mysqladmin", "ping", "-h", "localhost"]
      interval: 10s
      timeout: 5s
      retries: 5

volumes:
  mysql_data:
`;
    
    const composePath = path.join(ROOT_DIR, 'docker-compose.yml');
    fs.writeFileSync(composePath, dockerCompose);

    return new Promise((resolve, reject) => {
      const docker = spawn('docker-compose', ['up', '-d'], { 
        cwd: ROOT_DIR,
        stdio: 'inherit'
      });
      
      docker.on('close', async (code) => {
        if (code === 0) {
          this.log('DOCKER', 'MySQL container started', 'success');
          // Wait for MySQL to be ready
          await waitOn({ resources: ['tcp:localhost:3306'], timeout: 60000 });
          resolve();
        } else {
          reject(new Error('Failed to start MySQL container'));
        }
      });
    });
  }

  async installDependencies() {
    // Backend dependencies (Cargo handles this automatically on build)
    
    // Frontend dependencies
    this.log('STARTUP', 'Installing frontend dependencies...');
    const frontendNodeModules = path.join(FRONTEND_DIR, 'node_modules');
    if (!fs.existsSync(frontendNodeModules)) {
      await this.runCommand('npm', ['install'], FRONTEND_DIR, 'NPM');
    } else {
      this.log('STARTUP', 'Frontend dependencies already installed', 'success');
    }
  }

  async initializeDatabase() {
    this.log('DB', 'Initializing database schema...');
    await this.runCommand('node', ['scripts/init-db.js'], ROOT_DIR, 'DB');
  }

  async buildBackend() {
    this.log('BUILD', 'Building Rust backend...');
    await this.runCommand('cargo', ['build', '--release'], BACKEND_DIR, 'CARGO');
  }

  startBackend() {
    this.log('BACKEND', 'Starting Rust backend service...');
    
    const env = {
      ...process.env,
      RUST_LOG: process.env.RUST_LOG || 'info,usb_device_monitor=debug',
      DATABASE_URL: process.env.DATABASE_URL || 'mysql://usb_monitor:usb_monitor@localhost:3306/usb_monitor',
      API_ADDR: process.env.API_ADDR || '0.0.0.0:8080',
    };

    const backend = spawn('cargo', ['run', '--release'], {
      cwd: BACKEND_DIR,
      env,
      stdio: ['ignore', 'pipe', 'pipe'],
    });

    backend.stdout.on('data', (data) => {
      const output = data.toString().trim();
      if (output) this.log('BACKEND', output);
    });

    backend.stderr.on('data', (data) => {
      const output = data.toString().trim();
      if (output) this.log('BACKEND', output, 'warn');
    });

    backend.on('close', (code) => {
      if (!this.shuttingDown) {
        this.log('BACKEND', `Process exited with code ${code}`, 'error');
      }
    });

    this.processes.set('backend', backend);
    return backend;
  }

  startFrontend() {
    this.log('FRONTEND', 'Starting Vue frontend (Vite)...');
    
    const frontend = spawn('npm', ['run', 'dev'], {
      cwd: FRONTEND_DIR,
      stdio: ['ignore', 'pipe', 'pipe'],
      shell: true,
    });

    frontend.stdout.on('data', (data) => {
      const output = data.toString().trim();
      if (output) this.log('FRONTEND', output);
    });

    frontend.stderr.on('data', (data) => {
      const output = data.toString().trim();
      if (output) this.log('FRONTEND', output, 'warn');
    });

    frontend.on('close', (code) => {
      if (!this.shuttingDown) {
        this.log('FRONTEND', `Process exited with code ${code}`, 'error');
      }
    });

    this.processes.set('frontend', frontend);
    return frontend;
  }

  runCommand(command, args, cwd, label) {
    return new Promise((resolve, reject) => {
      const proc = spawn(command, args, { cwd, stdio: 'inherit', shell: true });
      proc.on('close', (code) => {
        if (code === 0) {
          this.log(label, 'Completed successfully', 'success');
          resolve();
        } else {
          this.log(label, `Failed with code ${code}`, 'error');
          reject(new Error(`${command} ${args.join(' ')} failed`));
        }
      });
    });
  }

  async waitForServices() {
    this.log('STARTUP', 'Waiting for services to be ready...');
    
    // Wait for backend API
    try {
      await waitOn({ resources: ['http://localhost:8080/health'], timeout: 60000 });
      this.log('STARTUP', 'Backend API is ready', 'success');
    } catch (e) {
      this.log('STARTUP', 'Backend API did not start in time', 'warn');
    }

    // Wait for frontend
    try {
      await waitOn({ resources: ['http://localhost:3000'], timeout: 60000 });
      this.log('STARTUP', 'Frontend is ready', 'success');
    } catch (e) {
      this.log('STARTUP', 'Frontend did not start in time', 'warn');
    }
  }

  printAccessInfo() {
    console.log('\n' + '='.repeat(60));
    console.log('  USB Device Monitor - Running');
    console.log('='.repeat(60));
    console.log('  Admin Panel:     http://localhost:3000');
    console.log('  Backend API:     http://localhost:8080');
    console.log('  API Health:      http://localhost:8080/health');
    console.log('  API Docs:        http://localhost:8080/api (if enabled)');
    console.log('='.repeat(60));
    console.log('  Press Ctrl+C to stop all services');
    console.log('='.repeat(60) + '\n');
  }

  shutdown() {
    this.shuttingDown = true;
    this.log('STARTUP', 'Shutting down all services...');
    
    for (const [name, proc] of this.processes) {
      this.log('STARTUP', `Stopping ${name}...`);
      proc.kill('SIGTERM');
    }

    // Force kill after 5 seconds
    setTimeout(() => {
      for (const [name, proc] of this.processes) {
        if (!proc.killed) {
          this.log('STARTUP', `Force killing ${name}...`, 'warn');
          proc.kill('SIGKILL');
        }
      }
      process.exit(0);
    }, 5000);
  }
}

async function main() {
  const manager = new ServiceManager();

  // Handle shutdown signals
  process.on('SIGINT', () => manager.shutdown());
  process.on('SIGTERM', () => manager.shutdown());

  try {
    await manager.checkPrerequisites();
    await manager.installDependencies();
    await manager.initializeDatabase();
    await manager.buildBackend();

    manager.startBackend();
    manager.startFrontend();

    await manager.waitForServices();
    manager.printAccessInfo();

    // Keep process alive
    await new Promise(() => {});
  } catch (error) {
    manager.log('STARTUP', `Startup failed: ${error.message}`, 'error');
    manager.shutdown();
    process.exit(1);
  }
}

main();