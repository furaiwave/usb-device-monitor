#!/usr/bin/env node
/**
 * Database Initialization Script
 * Creates the database and tables if they don't exist
 */

require('dotenv').config();
const mysql = require('mysql2/promise');

const DB_CONFIG = {
  host: process.env.DB_HOST || 'localhost',
  port: parseInt(process.env.DB_PORT || '3306'),
  user: process.env.DB_USER || 'root',
  password: process.env.DB_PASSWORD || 'rootpassword',
  database: process.env.DB_NAME || 'usb_monitor',
  // For initial creation, connect without database
  multipleStatements: true,
};

async function initializeDatabase() {
  console.log('Initializing database...');
  console.log(`Host: ${DB_CONFIG.host}:${DB_CONFIG.port}`);
  console.log(`Database: ${DB_CONFIG.database}`);
  console.log(`User: ${DB_CONFIG.user}`);

  let connection;
  
  try {
    // First, connect without database to create it
    const rootConnection = await mysql.createConnection({
      host: DB_CONFIG.host,
      port: DB_CONFIG.port,
      user: DB_CONFIG.user,
      password: DB_CONFIG.password,
      multipleStatements: true,
    });

    // Create database if not exists
    await rootConnection.execute(`
      CREATE DATABASE IF NOT EXISTS \`${DB_CONFIG.database}\` 
      CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci
    `);
    console.log(`Database '${DB_CONFIG.database}' created/verified`);

    // Create user if not exists (for non-root access)
    await rootConnection.execute(`
      CREATE USER IF NOT EXISTS '${DB_CONFIG.user}'@'%' IDENTIFIED BY '${DB_CONFIG.password}'
    `);
    
    // Grant privileges
    await rootConnection.execute(`
      GRANT ALL PRIVILEGES ON \`${DB_CONFIG.database}\`.* TO '${DB_CONFIG.user}'@'%'
    `);
    await rootConnection.execute('FLUSH PRIVILEGES');
    console.log(`User '${DB_CONFIG.user}' created/verified with privileges`);

    await rootConnection.end();

    // Now connect to the database and create tables
    connection = await mysql.createConnection(DB_CONFIG);
    console.log('Connected to database');

    // Create tables
    await createTables(connection);
    console.log('All tables created successfully');

    // Insert default whitelist entries
    await insertDefaultWhitelist(connection);
    console.log('Default whitelist entries inserted');

    console.log('\nDatabase initialization completed successfully!');
    console.log('\nConnection string:');
    console.log(`mysql://${DB_CONFIG.user}:${DB_CONFIG.password}@${DB_CONFIG.host}:${DB_CONFIG.port}/${DB_CONFIG.database}`);

  } catch (error) {
    console.error('Database initialization failed:', error.message);
    process.exit(1);
  } finally {
    if (connection) await connection.end();
  }
}

async function createTables(connection) {
  const tables = [
    // Whitelist table
    `CREATE TABLE IF NOT EXISTS \`whitelist\` (
      \`id\` CHAR(36) NOT NULL PRIMARY KEY,
      \`vid\` VARCHAR(4) NOT NULL,
      \`pid\` VARCHAR(4) NOT NULL,
      \`serial_number\` VARCHAR(255),
      \`description\` VARCHAR(512),
      \`added_by\` VARCHAR(255),
      \`created_at\` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
      \`updated_at\` TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
      UNIQUE KEY \`uk_vid_pid_serial\` (\`vid\`, \`pid\`, \`serial_number\`)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;`,

    // Device events table
    `CREATE TABLE IF NOT EXISTS \`device_events\` (
      \`id\` CHAR(36) NOT NULL PRIMARY KEY,
      \`event_type\` ENUM('connected', 'disconnected', 'blocked', 'quarantined', 'approved', 'whitelisted', 'suspicious') NOT NULL,
      \`vid\` VARCHAR(4) NOT NULL,
      \`pid\` VARCHAR(4) NOT NULL,
      \`serial_number\` VARCHAR(255),
      \`device_class\` VARCHAR(50),
      \`device_subclass\` VARCHAR(50),
      \`device_protocol\` VARCHAR(50),
      \`manufacturer\` VARCHAR(255),
      \`product\` VARCHAR(255),
      \`interfaces_json\` JSON,
      \`action_taken\` VARCHAR(50),
      \`user_name\` VARCHAR(255),
      \`computer_name\` VARCHAR(255),
      \`details\` TEXT,
      \`created_at\` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
      INDEX \`idx_event_type\` (\`event_type\`),
      INDEX \`idx_vid_pid\` (\`vid\`, \`pid\`),
      INDEX \`idx_created_at\` (\`created_at\`),
      INDEX \`idx_serial\` (\`serial_number\`)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;`,

    // Quarantine decisions table
    `CREATE TABLE IF NOT EXISTS \`quarantine_decisions\` (
      \`id\` CHAR(36) NOT NULL PRIMARY KEY,
      \`event_id\` CHAR(36) NOT NULL,
      \`decision\` ENUM('approve', 'block', 'whitelist') NOT NULL,
      \`decided_by\` VARCHAR(255),
      \`reason\` TEXT,
      \`created_at\` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
      FOREIGN KEY (\`event_id\`) REFERENCES \`device_events\`(\`id\`) ON DELETE CASCADE
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;`,

    // BadUSB detections table
    `CREATE TABLE IF NOT EXISTS \`badusb_detections\` (
      \`id\` CHAR(36) NOT NULL PRIMARY KEY,
      \`event_id\` CHAR(36) NOT NULL,
      \`expected_class\` VARCHAR(50),
      \`actual_class\` VARCHAR(50),
      \`expected_subclass\` VARCHAR(50),
      \`actual_subclass\` VARCHAR(50),
      \`description\` TEXT,
      \`created_at\` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
      FOREIGN KEY (\`event_id\`) REFERENCES \`device_events\`(\`id\`) ON DELETE CASCADE,
      INDEX \`idx_event_id\` (\`event_id\`)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;`,
  ];

  for (const sql of tables) {
    await connection.execute(sql);
  }
}

async function insertDefaultWhitelist(connection) {
  // Common trusted devices - user should customize these
  const defaultEntries = [
    // Example: Generic HID devices (keyboards, mice) - wildcard serial
    { vid: '046D', pid: 'C52B', serial: null, desc: 'Logitech Unifying Receiver', added: 'system' },
    { vid: '046D', pid: 'C534', serial: null, desc: 'Logitech USB Receiver', added: 'system' },
    { vid: '045E', pid: '00DB', serial: null, desc: 'Microsoft Natural Ergonomic Keyboard 4000', added: 'system' },
    { vid: '045E', pid: '0745', serial: null, desc: 'Microsoft Nano Transceiver', added: 'system' },
    // YubiKeys
    { vid: '1050', pid: '0407', serial: null, desc: 'YubiKey 5 Series', added: 'system' },
    { vid: '1050', pid: '0410', serial: null, desc: 'YubiKey 5 NFC', added: 'system' },
    // Common storage - user should add specific serials
    // { vid: '0781', pid: '5581', serial: 'YOUR_SERIAL', desc: 'SanDisk Ultra Fit', added: 'system' },
  ];

  for (const entry of defaultEntries) {
    const id = generateUuid();
    const now = new Date().toISOString().slice(0, 19).replace('T', ' ');
    
    await connection.execute(
      `INSERT IGNORE INTO \`whitelist\` (id, vid, pid, serial_number, description, added_by, created_at, updated_at)
       VALUES (?, ?, ?, ?, ?, ?, ?, ?)`,
      [id, entry.vid, entry.pid, entry.serial, entry.desc, entry.added, now, now]
    );
  }
}

function generateUuid() {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, (c) => {
    const r = Math.random() * 16 | 0;
    const v = c === 'x' ? r : (r & 0x3 | 0x8);
    return v.toString(16);
  });
}

// Run initialization
initializeDatabase();