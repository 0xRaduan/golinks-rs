# Security Policy

## Supported Versions

We release patches for security vulnerabilities for the following versions:

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take the security of GoLinks-rs seriously. If you believe you have found a security vulnerability, please report it to us as described below.

### Please Do Not

- Open a public GitHub issue for security vulnerabilities
- Disclose the vulnerability publicly before it has been addressed

### Please Do

**Report security vulnerabilities by emailing:**

Create an issue on GitHub with the title "Security Issue" and we will contact you privately, or contact the repository owner directly through GitHub.

### What to Include

Please include the following information in your report:

- Type of vulnerability
- Full paths of source file(s) related to the vulnerability
- Location of the affected source code (tag/branch/commit or direct URL)
- Step-by-step instructions to reproduce the issue
- Proof-of-concept or exploit code (if possible)
- Impact of the vulnerability, including how an attacker might exploit it

### Response Timeline

- **Initial Response**: Within 48 hours
- **Status Update**: Within 7 days
- **Fix Timeline**: Depends on severity and complexity

### Vulnerability Severity

We use the following severity levels:

- **Critical**: Remote code execution, authentication bypass
- **High**: Data exposure, privilege escalation
- **Medium**: XSS, CSRF, denial of service
- **Low**: Information disclosure, minor security issues

## Security Best Practices

When deploying GoLinks-rs in production:

### Network Security

1. **Use IP Allowlisting**: Restrict access to trusted networks only
   ```bash
   GOLINKS_IP_ALLOWLIST=192.168.1.0/24,10.0.0.0/8
   ```

2. **Enable Authentication**: Protect the admin panel with HTTP Basic Auth
   ```bash
   GOLINKS_AUTH_USER=admin
   GOLINKS_AUTH_PASS=strong-password-here
   ```

3. **Deploy Behind Reverse Proxy**: Use nginx or Caddy with HTTPS
   ```nginx
   server {
       listen 443 ssl;
       server_name go.example.com;

       ssl_certificate /path/to/cert.pem;
       ssl_certificate_key /path/to/key.pem;

       location / {
           proxy_pass http://localhost:8080;
           proxy_set_header X-Real-IP $remote_addr;
       }
   }
   ```

4. **Trust Proxy Headers**: When behind a reverse proxy
   ```bash
   GOLINKS_TRUST_PROXY=true
   ```

### Data Security

1. **Backup Database Regularly**: SQLite file at `golinks.db`
   ```bash
   cp golinks.db golinks.db.backup.$(date +%Y%m%d)
   ```

2. **Secure File Permissions**:
   ```bash
   chmod 600 golinks.db
   chown golinks:golinks golinks.db
   ```

3. **Use Environment Variables**: Never hardcode credentials
   ```bash
   # Good: Use .env file
   echo "GOLINKS_AUTH_PASS=secret" >> .env

   # Bad: Don't commit secrets to git
   ```

### Access Control

1. **VPN-Only Access**: Deploy on private network accessible only via VPN
2. **Firewall Rules**: Restrict access at firewall level
3. **Rate Limiting**: Use reverse proxy for rate limiting

### Container Security

When using Docker:

1. **Run as Non-Root User**:
   ```dockerfile
   USER golinks
   ```

2. **Read-Only Filesystem** (where possible):
   ```yaml
   services:
     golinks:
       read_only: true
       tmpfs:
         - /tmp
       volumes:
         - ./data:/app/data:rw
   ```

3. **Security Scanning**: Scan images regularly
   ```bash
   docker scan golinks:latest
   ```

## Known Security Considerations

### SQLite Injection

The application uses SQLx with parameterized queries to prevent SQL injection. All user inputs are properly escaped.

### XSS Prevention

The admin panel uses proper HTML escaping for all user-generated content.

### Authentication

- Admin panel can be protected with HTTP Basic Auth
- No session management - stateless authentication
- Passwords should be strong and unique

### SSRF (Server-Side Request Forgery)

GoLinks redirects to user-provided URLs. Be aware that:
- Users can create links to internal services
- Consider network segmentation
- Use IP allowlisting for admin access

## Security Updates

We will:
- Announce security updates in GitHub releases
- Tag security releases with severity level
- Provide migration guides for breaking security fixes

## Acknowledgments

We appreciate the security research community and will acknowledge reporters in:
- Release notes (with permission)
- Security advisory (with permission)
- CONTRIBUTORS.md

Thank you for helping keep GoLinks-rs and its users safe!
