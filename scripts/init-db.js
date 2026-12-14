#!/usr/bin/env node
/**
 * Database Initialization Script
 * Creates the database and tables if they don't exist
 */

require('dotenv').config();
const { randomUUID } = require('crypto');
const mysql = require('mysql2/promise');

const DB_CONFIG = {
  host: process.env.DB_HOST || 'localhost',
  port: parseInt(process.env.DB_PORT || '3306', 10),
  user: process.env.DB_USER || 'usb_monitor',
  password: process.env.DB_PASSWORD || 'usb_monitor',
  database: process.env.DB_NAME || 'usb_monitor',
};

// MySQL 8 password exchange without TLS is only acceptable when nothing can sit in between
DB_CONFIG.allowPublicKeyRetrieval = ['localhost', '127.0.0.1', '::1'].includes(DB_CONFIG.host);

// Only used to create the database and the application user
const ADMIN = {
  user: process.env.DB_ROOT_USER || 'root',
  password: process.env.DB_ROOT_PASSWORD || 'rootpassword',
};

// A freshly started MySQL container accepts TCP connections before it is ready
async function connect(config, attempts = 30) {
  for (let attempt = 1; ; attempt++) {
    try {
      return await mysql.createConnection(config);
    } catch (error) {
      const notReady = ['ECONNREFUSED', 'ECONNRESET', 'PROTOCOL_CONNECTION_LOST'].includes(error.code);
      if (!notReady || attempt >= attempts) throw error;
      await new Promise((resolve) => setTimeout(resolve, 2000));
    }
  }
}

async function prepareServer() {
  let admin;
  try {
    admin = await connect({
      host: DB_CONFIG.host,
      port: DB_CONFIG.port,
      user: ADMIN.user,
      password: ADMIN.password,
      allowPublicKeyRetrieval: DB_CONFIG.allowPublicKeyRetrieval,
    });
    const database = admin.escapeId(DB_CONFIG.database);
    await admin.query(
      `CREATE DATABASE IF NOT EXISTS ${database} CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci`
    );
    if (DB_CONFIG.user !== 'root' && DB_CONFIG.user !== ADMIN.user) {
      const user = `${admin.escape(DB_CONFIG.user)}@'%'`;
      await admin.query(`CREATE USER IF NOT EXISTS ${user} IDENTIFIED BY ${admin.escape(DB_CONFIG.password)}`);
      await admin.query(`GRANT ALL PRIVILEGES ON ${database}.* TO ${user}`);
    }
    console.log(`Database '${DB_CONFIG.database}' and user '${DB_CONFIG.user}' verified`);
  } catch (error) {
    // Not fatal: the database may already be set up by an administrator
    console.warn(`Skipping server setup (no administrator access): ${error.message}`);
  } finally {
    if (admin) await admin.end();
  }
}

async function initializeDatabase() {
  console.log('Initializing database...');
  console.log(`Host: ${DB_CONFIG.host}:${DB_CONFIG.port}`);
  console.log(`Database: ${DB_CONFIG.database}`);
  console.log(`User: ${DB_CONFIG.user}`);

  let connection;

  try {
    await prepareServer();

    connection = await connect(DB_CONFIG);
    console.log('Connected to database');

    await createTables(connection);
    console.log('All tables created successfully');

    await insertDefaultWhitelist(connection);

    console.log('\nDatabase initialization completed successfully!');
  } catch (error) {
    console.error('Database initialization failed:', error.message);
    process.exitCode = 1;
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
  // Seed an empty table only: re-adding on every start would bring back entries
  // the administrator removed, and NULL serials are not covered by the unique key
  const [[{ count }]] = await connection.query('SELECT COUNT(*) AS count FROM `whitelist`');
  if (count > 0) {
    console.log('Whitelist already has entries, leaving it unchanged');
    return;
  }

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
    await connection.execute(
      `INSERT INTO \`whitelist\` (id, vid, pid, serial_number, description, added_by)
       VALUES (?, ?, ?, ?, ?, ?)`,
      [randomUUID(), entry.vid, entry.pid, entry.serial, entry.desc, entry.added]
    );
  }
  console.log('Default whitelist entries inserted');
}

// Run initialization
initializeDatabase();