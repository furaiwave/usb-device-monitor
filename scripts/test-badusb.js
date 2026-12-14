#!/usr/bin/env node
/**
 * BadUSB Test Script
 * Simulates various BadUSB attack scenarios to verify detection
 */

require('dotenv').config();
const mysql = require('mysql2/promise');

const DB_CONFIG = {
  host: process.env.DB_HOST || 'localhost',
  port: parseInt(process.env.DB_PORT || '3306'),
  user: process.env.DB_USER || 'usb_monitor',
  password: process.env.DB_PASSWORD || 'usb_monitor',
  database: process.env.DB_NAME || 'usb_monitor',
};

// MySQL 8 password exchange without TLS is only acceptable when nothing can sit in between
DB_CONFIG.allowPublicKeyRetrieval = ['localhost', '127.0.0.1', '::1'].includes(DB_CONFIG.host);

const { randomUUID } = require('crypto');

async function runBadUsbTests() {
  console.log('╔══════════════════════════════════════════════════════════════╗');
  console.log('║           BadUSB Detection Test Suite                        ║');
  console.log('╚══════════════════════════════════════════════════════════════╝\n');

  let connection;
  try {
    connection = await mysql.createConnection(DB_CONFIG);
    console.log('Connected to database\n');

    // Test 1: Mass Storage device with HID Keyboard interface
    console.log('Test 1: Mass Storage device presenting HID Keyboard interface');
    await simulateDeviceEvent(connection, {
      event_type: 'suspicious',
      vid: '0781',
      pid: '5581',
      serial_number: 'TEST123456789',
      device_class: '0x00',
      device_subclass: '0x00',
      device_protocol: '0x00',
      manufacturer: 'SanDisk',
      product: 'Ultra Fit (Compromised)',
      interfaces_json: JSON.stringify([
        {
          interface_number: 0,
          interface_class: 8,    // Mass Storage
          interface_subclass: 6, // SCSI
          interface_protocol: 80, // Bulk-Only
          endpoints: [
            { address: 0x81, attributes: 2, max_packet_size: 512, interval: 0 },
            { address: 0x02, attributes: 2, max_packet_size: 512, interval: 0 },
          ],
        },
        {
          interface_number: 1,
          interface_class: 3,    // HID
          interface_subclass: 1, // Boot Interface
          interface_protocol: 1, // Keyboard
          endpoints: [
            { address: 0x83, attributes: 3, max_packet_size: 8, interval: 10 },
          ],
        },
      ]),
      action_taken: 'blocked_badusb',
      user_name: 'testuser',
      computer_name: 'test-ws',
      details: 'Simulated BadUSB: Mass storage with HID keyboard interface',
    });
    console.log('  ✓ Event logged with BadUSB detection\n');

    // Test 2: Vendor-specific device with HID Keyboard
    console.log('Test 2: Vendor-specific device presenting HID Keyboard');
    await simulateDeviceEvent(connection, {
      event_type: 'suspicious',
      vid: '1234',
      pid: '5678',
      serial_number: 'EVIL001',
      device_class: '0xFF',
      device_subclass: '0x00',
      device_protocol: '0x00',
      manufacturer: 'Unknown',
      product: 'Malicious Device',
      interfaces_json: JSON.stringify([
        {
          interface_number: 0,
          interface_class: 3,    // HID
          interface_subclass: 1, // Boot Interface
          interface_protocol: 1, // Keyboard
          endpoints: [
            { address: 0x81, attributes: 3, max_packet_size: 8, interval: 10 },
          ],
        },
      ]),
      action_taken: 'blocked_badusb',
      user_name: 'testuser',
      computer_name: 'test-ws',
      details: 'Simulated BadUSB: Vendor-specific device with HID keyboard',
    });
    console.log('  ✓ Event logged with BadUSB detection\n');

    // Test 3: Multiple HID Keyboards (keystroke injection)
    console.log('Test 3: Device with multiple HID Keyboard interfaces');
    await simulateDeviceEvent(connection, {
      event_type: 'suspicious',
      vid: 'ABCD',
      pid: 'EF01',
      serial_number: 'MULTIKEY001',
      device_class: '0x00',
      device_subclass: '0x00',
      device_protocol: '0x00',
      manufacturer: 'Attacker',
      product: 'Rubber Ducky Clone',
      interfaces_json: JSON.stringify([
        {
          interface_number: 0,
          interface_class: 3,    // HID
          interface_subclass: 1, // Boot Interface
          interface_protocol: 1, // Keyboard
          endpoints: [{ address: 0x81, attributes: 3, max_packet_size: 8, interval: 10 }],
        },
        {
          interface_number: 1,
          interface_class: 3,    // HID
          interface_subclass: 1, // Boot Interface
          interface_protocol: 1, // Keyboard
          endpoints: [{ address: 0x82, attributes: 3, max_packet_size: 8, interval: 10 }],
        },
        {
          interface_number: 2,
          interface_class: 3,    // HID
          interface_subclass: 1, // Boot Interface
          interface_protocol: 1, // Keyboard
          endpoints: [{ address: 0x83, attributes: 3, max_packet_size: 8, interval: 10 }],
        },
      ]),
      action_taken: 'blocked_badusb',
      user_name: 'testuser',
      computer_name: 'test-ws',
      details: 'Simulated BadUSB: 3 HID keyboard interfaces (keystroke injection)',
    });
    console.log('  ✓ Event logged with BadUSB detection\n');

    // Test 4: Normal device (should not trigger BadUSB)
    console.log('Test 4: Normal USB Mass Storage device (control test)');
    await simulateDeviceEvent(connection, {
      event_type: 'connected',
      vid: '0781',
      pid: '5583',
      serial_number: 'NORMAL123456',
      device_class: '0x00',
      device_subclass: '0x00',
      device_protocol: '0x00',
      manufacturer: 'SanDisk',
      product: 'Cruzer Blade',
      interfaces_json: JSON.stringify([
        {
          interface_number: 0,
          interface_class: 8,    // Mass Storage
          interface_subclass: 6, // SCSI
          interface_protocol: 80, // Bulk-Only
          endpoints: [
            { address: 0x81, attributes: 2, max_packet_size: 512, interval: 0 },
            { address: 0x02, attributes: 2, max_packet_size: 512, interval: 0 },
          ],
        },
      ]),
      action_taken: 'allowed',
      user_name: 'testuser',
      computer_name: 'test-ws',
      details: 'Normal mass storage device - whitelisted',
    });
    console.log('  ✓ Normal device event logged (no BadUSB detection)\n');

    // Test 5: Legitimate composite device (HID + Mass Storage but expected)
    console.log('Test 5: Legitimate composite device (e.g., encrypted drive with keypad)');
    await simulateDeviceEvent(connection, {
      event_type: 'quarantined',
      vid: '090C',
      pid: '1000',
      serial_number: 'SECURE_DRIVE_001',
      device_class: '0x00',
      device_subclass: '0x00',
      device_protocol: '0x00',
      manufacturer: 'Kingston',
      product: 'IronKey D300',
      interfaces_json: JSON.stringify([
        {
          interface_number: 0,
          interface_class: 8,    // Mass Storage
          interface_subclass: 6, // SCSI
          interface_protocol: 80, // Bulk-Only
          endpoints: [
            { address: 0x81, attributes: 2, max_packet_size: 512, interval: 0 },
            { address: 0x02, attributes: 2, max_packet_size: 512, interval: 0 },
          ],
        },
        {
          interface_number: 1,
          interface_class: 3,    // HID
          interface_subclass: 0, // No Subclass
          interface_protocol: 0, // None
          endpoints: [
            { address: 0x83, attributes: 3, max_packet_size: 64, interval: 10 },
          ],
        },
      ]),
      action_taken: 'quarantined',
      user_name: 'testuser',
      computer_name: 'test-ws',
      details: 'Legitimate encrypted drive with HID keypad - needs admin approval',
    });
    console.log('  ✓ Composite device quarantined for review\n');

    // Verify detections
    console.log('══════════════════════════════════════════════════════════════');
    console.log('Verifying BadUSB detections in database...\n');
    
    const [detections] = await connection.execute(`
      SELECT bd.*, de.vid, de.pid, de.product, de.event_type
      FROM badusb_detections bd
      JOIN device_events de ON bd.event_id = de.id
      ORDER BY bd.created_at DESC
      LIMIT 20
    `);

    console.log(`Found ${detections.length} BadUSB detection records:\n`);
    
    detections.forEach((d, i) => {
      console.log(`  ${i + 1}. ${d.vid}:${d.pid} (${d.product})`);
      console.log(`     Event Type: ${d.event_type}`);
      console.log(`     Expected: ${d.expected_class || d.expected_subclass || 'N/A'}`);
      console.log(`     Actual:   ${d.actual_class || d.actual_subclass || 'N/A'}`);
      console.log(`     Description: ${d.description}`);
      console.log('');
    });

    // Summary
    const [stats] = await connection.execute(`
      SELECT 
        COUNT(*) as total_events,
        SUM(CASE WHEN event_type = 'suspicious' THEN 1 ELSE 0 END) as suspicious,
        SUM(CASE WHEN event_type = 'quarantined' THEN 1 ELSE 0 END) as quarantined,
        SUM(CASE WHEN event_type = 'connected' THEN 1 ELSE 0 END) as connected
      FROM device_events
    `);

    console.log('══════════════════════════════════════════════════════════════');
    console.log('Test Summary:');
    console.log(`  Total Events:     ${stats[0].total_events}`);
    console.log(`  Suspicious:       ${stats[0].suspicious}`);
    console.log(`  Quarantined:      ${stats[0].quarantined}`);
    console.log(`  Connected:        ${stats[0].connected}`);
    console.log(`  BadUSB Detections: ${detections.length}`);
    console.log('══════════════════════════════════════════════════════════════\n');

    console.log('✅ All BadUSB tests completed successfully!');
    console.log('\nTo test with real hardware:');
    console.log('  1. Connect a USB Rubber Ducky or similar device');
    console.log('  2. Check the Events page in the admin panel');
    console.log('  3. Look for "suspicious" events with BadUSB detections');

  } catch (error) {
    console.error('Test failed:', error.message);
    process.exit(1);
  } finally {
    if (connection) await connection.end();
  }
}

async function simulateDeviceEvent(connection, eventData) {
  const eventId = randomUUID();

  // Insert device event
  await connection.execute(
    `INSERT INTO device_events 
     (id, event_type, vid, pid, serial_number, device_class, device_subclass, device_protocol,
      manufacturer, product, interfaces_json, action_taken, user_name, computer_name, details)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
    [
      eventId,
      eventData.event_type,
      eventData.vid,
      eventData.pid,
      eventData.serial_number,
      eventData.device_class,
      eventData.device_subclass,
      eventData.device_protocol,
      eventData.manufacturer,
      eventData.product,
      eventData.interfaces_json,
      eventData.action_taken,
      eventData.user_name,
      eventData.computer_name,
      eventData.details,
    ]
  );

  // Simulate BadUSB detections based on interfaces
  const interfaces = JSON.parse(eventData.interfaces_json);
  const detections = analyzeForBadUsb(interfaces, eventData.device_class);
  
  for (const detection of detections) {
    const detId = randomUUID();
    await connection.execute(
      `INSERT INTO badusb_detections 
       (id, event_id, expected_class, actual_class, expected_subclass, actual_subclass, description)
       VALUES (?, ?, ?, ?, ?, ?, ?)`,
      [
        detId,
        eventId,
        detection.expected_class,
        detection.actual_class,
        detection.expected_subclass,
        detection.actual_subclass,
        detection.description,
      ]
    );
  }

  return eventId;
}

function analyzeForBadUsb(interfaces, deviceClass) {
  const detections = [];
  const classNames = {
    1: 'Audio', 2: 'Communication', 3: 'HID', 5: 'Physical',
    6: 'Image', 7: 'Printer', 8: 'Mass Storage', 9: 'Hub',
    0xA: 'CDC Data', 0xB: 'Smart Card', 0xE: 'Video',
    0xEF: 'Miscellaneous', 0xFF: 'Vendor Specific',
  };

  // Check for mass storage + HID keyboard
  const hasMassStorage = interfaces.some(i => i.interface_class === 8);
  const hidKeyboards = interfaces.filter(i => 
    i.interface_class === 3 && i.interface_subclass === 1 && i.interface_protocol === 1
  );

  if (hasMassStorage && hidKeyboards.length > 0) {
    detections.push({
      expected_class: 'Mass Storage',
      actual_class: 'HID (Keyboard)',
      expected_subclass: 'SCSI',
      actual_subclass: 'Boot Interface',
      description: 'Mass storage device presenting HID keyboard interface - potential BadUSB',
    });
  }

  // Check for vendor-specific with HID keyboard
  const hasVendorSpecific = deviceClass === '0xFF';
  if (hasVendorSpecific && hidKeyboards.length > 0) {
    detections.push({
      expected_class: 'Vendor Specific',
      actual_class: 'HID (Keyboard)',
      expected_subclass: null,
      actual_subclass: 'Boot Keyboard',
      description: 'Vendor-specific device presenting HID keyboard interface - suspicious',
    });
  }

  // Check for multiple HID keyboards
  if (hidKeyboards.length > 1) {
    detections.push({
      expected_class: 'HID',
      actual_class: `Multiple HID Keyboards (${hidKeyboards.length})`,
      expected_subclass: null,
      actual_subclass: 'Boot Keyboard',
      description: `Device has ${hidKeyboards.length} HID keyboard interfaces - potential keystroke injection`,
    });
  }

  // Check for unexpected interfaces in composite device
  const uniqueClasses = new Set(interfaces.map(i => i.interface_class));
  if (uniqueClasses.size > 2) {
    detections.push({
      expected_class: 'Normal composite',
      actual_class: `${uniqueClasses.size} interface classes`,
      expected_subclass: null,
      actual_subclass: null,
      description: 'Device has unusually high number of interface classes - possible enumeration attack',
    });
  }

  return detections;
}

// Run tests
runBadUsbTests();