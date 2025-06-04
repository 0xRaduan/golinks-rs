#!/bin/bash

echo "🚀 Testing GoLinks Pattern-Based Dynamic Links"
echo "============================================="
echo ""

# Test 1: Pattern with {*} in the middle
echo "1. Creating 'issue' link with pattern: github.com/myorg/{*}/issues"
curl -s -X POST http://localhost:8080/_/api/links \
  -H "Content-Type: application/json" \
  -d '{"short":"issue","url":"https://github.com/myorg/{*}/issues","is_dynamic":true}' \
  | jq '.short, .url, .is_dynamic'

echo ""
echo "   Testing: http://localhost:8080/issue/universe"
LOCATION=$(curl -s -I http://localhost:8080/issue/universe | grep -i "location:" | cut -d' ' -f2 | tr -d '\r')
echo "   Redirects to: $LOCATION"

# Test 2: JIRA-style pattern
echo ""
echo "2. Creating 'jira' link with pattern: mycompany.atlassian.net/browse/PROJ-{*}"
curl -s -X POST http://localhost:8080/_/api/links \
  -H "Content-Type: application/json" \
  -d '{"short":"jira","url":"https://mycompany.atlassian.net/browse/PROJ-{*}","is_dynamic":true}' \
  | jq '.short, .url, .is_dynamic'

echo ""
echo "   Testing: http://localhost:8080/jira/123"
LOCATION=$(curl -s -I http://localhost:8080/jira/123 | grep -i "location:" | cut -d' ' -f2 | tr -d '\r')
echo "   Redirects to: $LOCATION"

# Test 3: Backward compatibility (append-only)
echo ""
echo "3. Creating 'gh' link without pattern (append-only)"
curl -s -X POST http://localhost:8080/_/api/links \
  -H "Content-Type: application/json" \
  -d '{"short":"gh","url":"https://github.com/myorg","is_dynamic":true}' \
  | jq '.short, .url, .is_dynamic'

echo ""
echo "   Testing: http://localhost:8080/gh/repo/file.txt"
LOCATION=$(curl -s -I http://localhost:8080/gh/repo/file.txt | grep -i "location:" | cut -d' ' -f2 | tr -d '\r')
echo "   Redirects to: $LOCATION"

echo ""
echo "✅ All pattern types demonstrated!"
echo ""
echo "Visit http://localhost:8080/_/admin to see and manage these links"