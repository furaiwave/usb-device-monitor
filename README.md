# USB Device Monitor

A comprehensive USB device control system for Windows/Linux that enforces whitelist-based access control, logs all USB events to MySQL, and provides BadUSB protection with a Vue.js admin panel.

## Features

- **Whitelist Enforcement**: Only allow devices with approved VID/PID/Serial Number combinations
- **Quarantine Mode**: Unknown devices are quarantined awaiting admin approval
- **Event Logging**: All USB events (connect, disconnect, block, approve) logged to MySQL with full device details
- **BadUSB Detection**: Analyzes USB descriptors for class mismatches, HID spoofing, and other attack vectors
- **Admin Panel**: Vue.js dashboard for monitoring, managing whitelist, and reviewing quarantined devices
- **Single Command Startup**: `npm start` launches everything (MySQL, Rust backend, Vue frontend)

> **Limitation:** the service detects and records devices, but it does not yet disable them
> in the operating system. "Blocked" and "quarantined" are records and decisions in the audit
> log; a blocked device keeps working until you unplug it or block it with OS policies.

## Architecture

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   Vue.js SPA    │────▶│  Rust Backend   │────▶│   MySQL 8.0     │
│   (Port 3000)   │     │  (Port 8080)    │     │   (Port 3306)   │
└─────────────────┘     └─────────────────┘     └─────────────────┘
                              │
                              ▼
                       ┌─────────────────┐
                       │  USB Monitor    │
                       │  (libusb/rusb)  │
                       └─────────────────┘
```

## Quick Start

### Prerequisites

- **Node.js** 18+
- **Rust** 1.70+ (install via [rustup.rs](https://rustup.rs))
- **MySQL** 8.0+ (or Docker)
- **libusb** development headers:
  - Ubuntu/Debian: `sudo apt-get install libudev-dev libusb-1.0-0-dev`
  - Fedora: `sudo dnf install libudev-devel libusbx-devel`
  - macOS: `brew install libusb`
  - Windows: Included with Rust toolchain

### Installation

```bash
# Clone the repository
git clone <repository-url>
cd usb-device-monitor

# Install the dependencies of the startup scripts
npm install

# Copy environment template and customize
cp .env.example .env
# Edit .env with your database credentials

# Start everything with one command
npm start
```

This will:
1. Start MySQL (via Docker if not running locally)
2. Install frontend dependencies
3. Initialize database schema
4. Build and start Rust backend
5. Start Vue frontend dev server

### Access Points

- **Admin Panel**: http://localhost:3000
- **Backend API**: http://localhost:8080
- **Health Check**: http://localhost:8080/health

## Configuration

All configuration is via environment variables (`.env` file):

```env
# Database
DB_HOST=localhost
DB_PORT=3306
DB_NAME=usb_monitor
DB_USER=usb_monitor
DB_PASSWORD=usb_monitor

# Backend
# The API has no authentication, keep it on localhost
API_ADDR=127.0.0.1:8080
RUST_LOG=info,usb_device_monitor=debug

# USB Monitor
QUARANTINE_ENABLED=true
AUTO_BLOCK_SUSPICIOUS=true
SCAN_INTERVAL=2
```

## Whitelist Management

Devices are identified by:
- **VID** (Vendor ID) - 4 hex digits
- **PID** (Product ID) - 4 hex digits  
- **Serial Number** - Optional (empty = wildcard, matches any serial)

### Adding Devices

1. Via Admin Panel: Navigate to **Whitelist** → **Add Entry**
2. Via API: `POST /api/whitelist` with `{vid, pid, serial_number, description}`
3. Via SQL: Insert into `whitelist` table

### Default Whitelist

The system includes common trusted devices:
- Logitech Unifying Receivers
- Microsoft Keyboards/Mice
- YubiKeys (all models)
- Google Titan Security Keys

**Important**: In production, replace wildcard entries with specific serial numbers!

## BadUSB Protection

The system detects these attack patterns:

| Detection | Description |
|-----------|-------------|
| **Class Mismatch** | Device class doesn't match any interface class |
| **Mass Storage + HID Keyboard** | Storage device pretending to be a keyboard |
| **Vendor Specific + HID Keyboard** | Unknown device with keyboard interface |
| **Multiple HID Keyboards** | Keystroke injection (Rubber Ducky style) |
| **Too Many Interfaces** | Enumeration attack / descriptor fuzzing |

When detected:
- Event logged as `suspicious` (with `AUTO_BLOCK_SUSPICIOUS=false` the findings are only attached to the event)
- Detailed analysis stored in `badusb_detections` table
- Visible in Admin Panel → **BadUSB Detections**

## Admin Panel Guide

### Dashboard
- Real-time statistics (connected, blocked, quarantined, suspicious)
- Event type distribution chart
- 24-hour timeline
- Recent events table

### Devices
- Currently connected USB devices
- Interface details (class, subclass, protocol, endpoints)
- Quick actions: Approve, Block, Add to Whitelist

### Event Log
- Filterable, paginated event history
- Filters: event type, VID/PID, serial, user, date range
- Drill-down to see full USB descriptors
- Quarantine actions for pending devices

### Whitelist
- Manage allowed devices
- Add/edit/delete entries
- Wildcard serial support

### BadUSB Detections
- Dedicated view for security analysis
- Detection type categorization
- Expected vs actual class comparison

### Settings
- Read-only view of the configuration the running backend uses
- Change values in `.env` and restart the backend

## API Reference

### Whitelist
```
GET    /api/whitelist              # List all entries
POST   /api/whitelist              # Add entry
PUT    /api/whitelist/:id          # Update entry
DELETE /api/whitelist/:id          # Remove entry
```

### Events
```
GET /api/events                    # List events (with filters)
GET /api/events/:id                # Get event details
GET /api/events/stats              # Statistics summary
GET /api/events/timeline           # Hourly counts for the last 24 hours
GET /api/devices                   # Devices plugged in right now
GET /api/settings                  # Effective configuration (no credentials)
```

### Quarantine Actions
```
POST /api/quarantine/:id/approve   # Approve device
POST /api/quarantine/:id/block     # Block device
POST /api/quarantine/:id/whitelist # Add to whitelist
```

### BadUSB
```
GET /api/badusb                    # Latest detections
GET /api/badusb/:event_id          # Get detections for event
```

## Testing BadUSB Detection

```bash
# Run simulated attack tests
npm run test:badusb
```

This inserts test events with various BadUSB patterns and verifies detections are created.

### Manual Testing with Hardware

1. **USB Rubber Ducky / MalDuino**: Connect and observe `suspicious` event with "HID Keyboard Spoof" detection
2. **Modified Flash Drive**: Flash BadUSB firmware to a USB drive
3. **Composite Device**: Connect a device with unexpected interface combinations

## Database Schema

```sql
-- Whitelist
whitelist (id, vid, pid, serial_number, description, added_by, created_at, updated_at)

-- Events
device_events (id, event_type, vid, pid, serial_number, device_class, device_subclass, 
               device_protocol, manufacturer, product, interfaces_json, action_taken,
               user_name, computer_name, details, created_at)

-- Quarantine Decisions
quarantine_decisions (id, event_id, decision, decided_by, reason, created_at)

-- BadUSB Detections
badusb_detections (id, event_id, expected_class, actual_class, expected_subclass, 
                   actual_subclass, description, created_at)
```

## Production Deployment

### Systemd Service (Linux)

Create `/etc/systemd/system/usb-monitor.service`:

```ini
[Unit]
Description=USB Device Monitor
After=network.target mysql.service

[Service]
Type=simple
WorkingDirectory=/opt/usb-device-monitor/backend
EnvironmentFile=/opt/usb-device-monitor/.env
ExecStart=/opt/usb-device-monitor/backend/target/release/usb-device-monitor
Restart=always
RestartSec=5
User=usbmonitor

[Install]
WantedBy=multi-user.target
```

### Windows Service

Use NSSM (Non-Sucking Service Manager):
```cmd
nssm install USBMonitor "C:\path\to\usb-device-monitor.exe"
nssm set USBMonitor AppDirectory "C:\path\to\backend"
nssm set USBMonitor AppEnvironmentExtra DATABASE_URL=mysql://...
nssm start USBMonitor
```

## Troubleshooting

### USB Access Denied (Linux)
```bash
# Add user to plugdev group
sudo usermod -a -G plugdev $USER
# Or run with sudo (not recommended for production)
sudo cargo run --release
```

### Windows: USB Not Detected
- Install WinUSB driver via Zadig for target devices
- Run as Administrator for full device access

### Database Connection Failed
- Verify MySQL is running: `docker-compose ps`
- Check credentials in `.env`
- Test connection: `mysql -h localhost -u usb_monitor -p`

### Frontend Build Errors
```bash
cd frontend
rm -rf node_modules package-lock.json
npm install
npm run build
```

## Security Considerations

1. **Run Backend with Minimal Privileges**: Create dedicated user, not root
2. **Secure Database**: Use strong passwords, enable SSL/TLS
3. **Network Isolation**: Bind API to localhost in production, use reverse proxy
4. **Audit Whitelist Changes**: Check `whitelist_audit` table regularly
5. **Monitor BadUSB Detections**: Set up alerts for `suspicious` events
6. **Physical Security**: This software cannot prevent physical USB port access

## License

MIT License - See LICENSE file for details.

## Contributing

1. Fork the repository
2. Create feature branch
3. Commit changes
4. Push to branch
5. Open Pull Request

## Support

For issues and feature requests, please open a GitHub issue.