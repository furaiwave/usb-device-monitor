-- USB Device Monitor Database Initialization
-- This script runs automatically when MySQL container starts for the first time

-- Create database user if not exists (for external connections)
CREATE USER IF NOT EXISTS 'usb_monitor'@'%' IDENTIFIED BY 'usb_monitor';
GRANT ALL PRIVILEGES ON `usb_monitor`.* TO 'usb_monitor'@'%';
FLUSH PRIVILEGES;

-- Use the database
USE `usb_monitor`;

-- ============================================
-- Whitelist Table
-- ============================================
CREATE TABLE IF NOT EXISTS `whitelist` (
    `id` CHAR(36) NOT NULL PRIMARY KEY,
    `vid` VARCHAR(4) NOT NULL,
    `pid` VARCHAR(4) NOT NULL,
    `serial_number` VARCHAR(255),
    `description` VARCHAR(512),
    `added_by` VARCHAR(255),
    `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    UNIQUE KEY `uk_vid_pid_serial` (`vid`, `pid`, `serial_number`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================
-- Device Events Table
-- ============================================
CREATE TABLE IF NOT EXISTS `device_events` (
    `id` CHAR(36) NOT NULL PRIMARY KEY,
    `event_type` ENUM('connected', 'disconnected', 'blocked', 'quarantined', 'approved', 'whitelisted', 'suspicious') NOT NULL,
    `vid` VARCHAR(4) NOT NULL,
    `pid` VARCHAR(4) NOT NULL,
    `serial_number` VARCHAR(255),
    `device_class` VARCHAR(50),
    `device_subclass` VARCHAR(50),
    `device_protocol` VARCHAR(50),
    `manufacturer` VARCHAR(255),
    `product` VARCHAR(255),
    `interfaces_json` JSON,
    `action_taken` VARCHAR(50),
    `user_name` VARCHAR(255),
    `computer_name` VARCHAR(255),
    `details` TEXT,
    `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX `idx_event_type` (`event_type`),
    INDEX `idx_vid_pid` (`vid`, `pid`),
    INDEX `idx_created_at` (`created_at`),
    INDEX `idx_serial` (`serial_number`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================
-- Quarantine Decisions Table
-- ============================================
CREATE TABLE IF NOT EXISTS `quarantine_decisions` (
    `id` CHAR(36) NOT NULL PRIMARY KEY,
    `event_id` CHAR(36) NOT NULL,
    `decision` ENUM('approve', 'block', 'whitelist') NOT NULL,
    `decided_by` VARCHAR(255),
    `reason` TEXT,
    `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (`event_id`) REFERENCES `device_events`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================
-- BadUSB Detections Table
-- ============================================
CREATE TABLE IF NOT EXISTS `badusb_detections` (
    `id` CHAR(36) NOT NULL PRIMARY KEY,
    `event_id` CHAR(36) NOT NULL,
    `expected_class` VARCHAR(50),
    `actual_class` VARCHAR(50),
    `expected_subclass` VARCHAR(50),
    `actual_subclass` VARCHAR(50),
    `description` TEXT,
    `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (`event_id`) REFERENCES `device_events`(`id`) ON DELETE CASCADE,
    INDEX `idx_event_id` (`event_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================
-- Default Whitelist Entries
-- ============================================
-- Common trusted device patterns (wildcard serial = any serial for this VID/PID)
-- Users should customize these for their environment

INSERT IGNORE INTO `whitelist` (`id`, `vid`, `pid`, `serial_number`, `description`, `added_by`, `created_at`, `updated_at`) VALUES
-- Logitech Unifying Receivers
(UUID(), '046D', 'C52B', NULL, 'Logitech Unifying Receiver', 'system', NOW(), NOW()),
(UUID(), '046D', 'C534', NULL, 'Logitech USB Receiver', 'system', NOW(), NOW()),
(UUID(), '046D', 'C539', NULL, 'Logitech USB Receiver', 'system', NOW(), NOW()),

-- Microsoft Keyboards/Mice
(UUID(), '045E', '00DB', NULL, 'Microsoft Natural Ergonomic Keyboard 4000', 'system', NOW(), NOW()),
(UUID(), '045E', '0745', NULL, 'Microsoft Nano Transceiver v1.0', 'system', NOW(), NOW()),
(UUID(), '045E', '07A5', NULL, 'Microsoft Wireless Receiver 1461C', 'system', NOW(), NOW()),
(UUID(), '045E', '0800', NULL, 'Microsoft Sculpt Ergonomic Keyboard', 'system', NOW(), NOW()),

-- YubiKeys (all models)
(UUID(), '1050', '0407', NULL, 'YubiKey 5 Series', 'system', NOW(), NOW()),
(UUID(), '1050', '0410', NULL, 'YubiKey 5 NFC', 'system', NOW(), NOW()),
(UUID(), '1050', '0116', NULL, 'YubiKey 4', 'system', NOW(), NOW()),
(UUID(), '1050', '0120', NULL, 'YubiKey NEO', 'system', NOW(), NOW()),
(UUID(), '1050', '0401', NULL, 'YubiKey Standard', 'system', NOW(), NOW()),

-- Google Titan Security Keys
(UUID(), '18D1', '5020', NULL, 'Google Titan Security Key', 'system', NOW(), NOW()),

-- Common HID devices (generic keyboards/mice)
-- Note: These use wildcard serial - in production, add specific serial numbers
(UUID(), '046D', 'C31C', NULL, 'Logitech Keyboard K120', 'system', NOW(), NOW()),
(UUID(), '046D', 'C077', NULL, 'Logitech Mouse M105', 'system', NOW(), NOW());

-- ============================================
-- Useful Views for Reporting
-- ============================================

-- View: Recent events with device info
CREATE OR REPLACE VIEW `v_recent_events` AS
SELECT 
    e.id,
    e.event_type,
    e.vid,
    e.pid,
    e.serial_number,
    e.manufacturer,
    e.product,
    e.action_taken,
    e.user_name,
    e.computer_name,
    e.details,
    e.created_at,
    COUNT(bd.id) as badusb_detection_count
FROM device_events e
LEFT JOIN badusb_detections bd ON e.id = bd.event_id
GROUP BY e.id
ORDER BY e.created_at DESC;

-- View: Devices pending quarantine decision
CREATE OR REPLACE VIEW `v_quarantine_pending` AS
SELECT 
    e.id,
    e.vid,
    e.pid,
    e.serial_number,
    e.manufacturer,
    e.product,
    e.interfaces_json,
    e.user_name,
    e.computer_name,
    e.details,
    e.created_at,
    COUNT(bd.id) as badusb_detection_count
FROM device_events e
LEFT JOIN badusb_detections bd ON e.id = bd.event_id
WHERE e.event_type = 'quarantined'
  AND NOT EXISTS (
    SELECT 1 FROM quarantine_decisions qd WHERE qd.event_id = e.id
  )
ORDER BY e.created_at;

-- View: BadUSB detection summary
CREATE OR REPLACE VIEW `v_badusb_summary` AS
SELECT 
    DATE(created_at) as detection_date,
    COUNT(*) as total_detections,
    COUNT(DISTINCT event_id) as affected_events,
    SUM(CASE WHEN expected_class = 'Mass Storage' AND actual_class LIKE '%HID%' THEN 1 ELSE 0 END) as mass_storage_hid_spoof,
    SUM(CASE WHEN expected_class = 'Vendor Specific' AND actual_class LIKE '%HID%' THEN 1 ELSE 0 END) as vendor_hid_spoof,
    SUM(CASE WHEN description LIKE '%Multiple HID%' THEN 1 ELSE 0 END) as multi_keyboard,
    SUM(CASE WHEN description LIKE '%unexpected%' THEN 1 ELSE 0 END) as unexpected_interface
FROM badusb_detections
GROUP BY DATE(created_at)
ORDER BY detection_date DESC;

-- ============================================
-- Stored Procedures
-- ============================================

-- Procedure: Approve quarantined device
DELIMITER //
CREATE PROCEDURE IF NOT EXISTS `sp_approve_device`(
    IN p_event_id CHAR(36),
    IN p_decided_by VARCHAR(255),
    IN p_reason TEXT
)
BEGIN
    INSERT INTO quarantine_decisions (id, event_id, decision, decided_by, reason)
    VALUES (UUID(), p_event_id, 'approve', p_decided_by, p_reason);
    
    UPDATE device_events 
    SET action_taken = 'approved' 
    WHERE id = p_event_id;
END //
DELIMITER ;

-- Procedure: Block device permanently
DELIMITER //
CREATE PROCEDURE IF NOT EXISTS `sp_block_device`(
    IN p_event_id CHAR(36),
    IN p_decided_by VARCHAR(255),
    IN p_reason TEXT
)
BEGIN
    INSERT INTO quarantine_decisions (id, event_id, decision, decided_by, reason)
    VALUES (UUID(), p_event_id, 'block', p_decided_by, p_reason);
    
    UPDATE device_events 
    SET action_taken = 'blocked' 
    WHERE id = p_event_id;
END //
DELIMITER ;

-- Procedure: Add device to whitelist from quarantine
DELIMITER //
CREATE PROCEDURE IF NOT EXISTS `sp_whitelist_device`(
    IN p_event_id CHAR(36),
    IN p_decided_by VARCHAR(255),
    IN p_reason TEXT
)
BEGIN
    DECLARE v_vid VARCHAR(4);
    DECLARE v_pid VARCHAR(4);
    DECLARE v_serial VARCHAR(255);
    
    SELECT vid, pid, serial_number INTO v_vid, v_pid, v_serial
    FROM device_events WHERE id = p_event_id;
    
    INSERT INTO whitelist (id, vid, pid, serial_number, description, added_by, created_at, updated_at)
    VALUES (UUID(), v_vid, v_pid, v_serial, p_reason, p_decided_by, NOW(), NOW())
    ON DUPLICATE KEY UPDATE
        description = p_reason,
        added_by = p_decided_by,
        updated_at = NOW();
    
    INSERT INTO quarantine_decisions (id, event_id, decision, decided_by, reason)
    VALUES (UUID(), p_event_id, 'whitelist', p_decided_by, p_reason);
    
    UPDATE device_events 
    SET action_taken = 'whitelisted' 
    WHERE id = p_event_id;
END //
DELIMITER ;

-- ============================================
-- Triggers for Audit Trail
-- ============================================

-- Trigger: Log whitelist changes
CREATE TABLE IF NOT EXISTS `whitelist_audit` (
    id CHAR(36) PRIMARY KEY,
    whitelist_id CHAR(36),
    action ENUM('INSERT', 'UPDATE', 'DELETE'),
    old_values JSON,
    new_values JSON,
    changed_by VARCHAR(255),
    changed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

DELIMITER //
CREATE TRIGGER IF NOT EXISTS `trg_whitelist_audit_insert`
AFTER INSERT ON `whitelist`
FOR EACH ROW
BEGIN
    INSERT INTO whitelist_audit (id, whitelist_id, action, new_values, changed_by)
    VALUES (UUID(), NEW.id, 'INSERT', JSON_OBJECT(
        'vid', NEW.vid, 'pid', NEW.pid, 'serial_number', NEW.serial_number,
        'description', NEW.description, 'added_by', NEW.added_by
    ), NEW.added_by);
END //

CREATE TRIGGER IF NOT EXISTS `trg_whitelist_audit_update`
AFTER UPDATE ON `whitelist`
FOR EACH ROW
BEGIN
    INSERT INTO whitelist_audit (id, whitelist_id, action, old_values, new_values, changed_by)
    VALUES (UUID(), NEW.id, 'UPDATE', JSON_OBJECT(
        'vid', OLD.vid, 'pid', OLD.pid, 'serial_number', OLD.serial_number,
        'description', OLD.description, 'added_by', OLD.added_by
    ), JSON_OBJECT(
        'vid', NEW.vid, 'pid', NEW.pid, 'serial_number', NEW.serial_number,
        'description', NEW.description, 'added_by', NEW.added_by
    ), NEW.added_by);
END //

CREATE TRIGGER IF NOT EXISTS `trg_whitelist_audit_delete`
BEFORE DELETE ON `whitelist`
FOR EACH ROW
BEGIN
    INSERT INTO whitelist_audit (id, whitelist_id, action, old_values, changed_by)
    VALUES (UUID(), OLD.id, 'DELETE', JSON_OBJECT(
        'vid', OLD.vid, 'pid', OLD.pid, 'serial_number', OLD.serial_number,
        'description', OLD.description, 'added_by', OLD.added_by
    ), 'system');
END //
DELIMITER ;