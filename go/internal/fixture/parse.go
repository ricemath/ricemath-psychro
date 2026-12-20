package fixture

import (
	"encoding/json"
	"fmt"
	"strconv"
	"strings"
	"unicode/utf16"
	"unicode/utf8"
)

const maxJSONDepth = 1000

type jsonParser struct {
	src   []byte
	pos   int
	depth int
}

func (p *jsonParser) skipSpace() {
	for p.pos < len(p.src) {
		switch p.src[p.pos] {
		case ' ', '\t', '\n', '\r':
			p.pos++
		default:
			return
		}
	}
}

func (p *jsonParser) eof() bool {
	p.skipSpace()
	return p.pos >= len(p.src)
}

func (p *jsonParser) parseValue() (any, error) {
	p.skipSpace()
	if p.pos >= len(p.src) {
		return nil, fmt.Errorf("json: unexpected end of input at byte %d", p.pos)
	}
	switch c := p.src[p.pos]; c {
	case '{':
		return p.parseObject()
	case '[':
		return p.parseArray()
	case '"':
		return p.parseString()
	case 't':
		return p.parseLiteral("true", true)
	case 'f':
		return p.parseLiteral("false", false)
	case 'n':
		return p.parseLiteral("null", nil)
	default:
		if c == '-' || (c >= '0' && c <= '9') {
			return p.parseNumber()
		}
		return nil, fmt.Errorf("json: unexpected byte %q at byte %d", c, p.pos)
	}
}

func (p *jsonParser) parseLiteral(lit string, val any) (any, error) {
	if len(p.src)-p.pos < len(lit) || string(p.src[p.pos:p.pos+len(lit)]) != lit {
		return nil, fmt.Errorf("json: invalid literal at byte %d", p.pos)
	}
	p.pos += len(lit)
	return val, nil
}

func (p *jsonParser) parseObject() (map[string]any, error) {
	p.depth++
	if p.depth > maxJSONDepth {
		return nil, fmt.Errorf("json: nesting depth exceeded %d", maxJSONDepth)
	}
	defer func() { p.depth-- }()

	p.pos++ // '{'
	p.skipSpace()
	obj := make(map[string]any)
	if p.pos < len(p.src) && p.src[p.pos] == '}' {
		p.pos++
		return obj, nil
	}
	for {
		p.skipSpace()
		key, err := p.parseString()
		if err != nil {
			return nil, err
		}
		p.skipSpace()
		if p.pos >= len(p.src) || p.src[p.pos] != ':' {
			return nil, fmt.Errorf("json: expected ':' after object key at byte %d", p.pos)
		}
		p.pos++
		val, err := p.parseValue()
		if err != nil {
			return nil, err
		}
		obj[key] = val
		p.skipSpace()
		if p.pos >= len(p.src) {
			return nil, fmt.Errorf("json: unterminated object at byte %d", p.pos)
		}
		switch p.src[p.pos] {
		case ',':
			p.pos++
		case '}':
			p.pos++
			return obj, nil
		default:
			return nil, fmt.Errorf("json: expected ',' or '}' at byte %d", p.pos)
		}
	}
}

func (p *jsonParser) parseArray() ([]any, error) {
	p.depth++
	if p.depth > maxJSONDepth {
		return nil, fmt.Errorf("json: nesting depth exceeded %d", maxJSONDepth)
	}
	defer func() { p.depth-- }()

	p.pos++ // '['
	p.skipSpace()
	arr := []any{}
	if p.pos < len(p.src) && p.src[p.pos] == ']' {
		p.pos++
		return arr, nil
	}
	for {
		val, err := p.parseValue()
		if err != nil {
			return nil, err
		}
		arr = append(arr, val)
		p.skipSpace()
		if p.pos >= len(p.src) {
			return nil, fmt.Errorf("json: unterminated array at byte %d", p.pos)
		}
		switch p.src[p.pos] {
		case ',':
			p.pos++
		case ']':
			p.pos++
			return arr, nil
		default:
			return nil, fmt.Errorf("json: expected ',' or ']' at byte %d", p.pos)
		}
	}
}

func (p *jsonParser) parseString() (string, error) {
	if p.pos >= len(p.src) || p.src[p.pos] != '"' {
		return "", fmt.Errorf("json: expected '\"' at byte %d", p.pos)
	}
	p.pos++
	start := p.pos
	for p.pos < len(p.src) {
		c := p.src[p.pos]
		if c == '"' {
			s := string(p.src[start:p.pos])
			p.pos++
			return s, nil
		}
		if c == '\\' {
			return p.parseEscapedString(start)
		}
		if c < 0x20 {
			return "", fmt.Errorf("json: unescaped control byte 0x%02x at byte %d", c, p.pos)
		}
		p.pos++
	}
	return "", fmt.Errorf("json: unterminated string at byte %d", p.pos)
}

func (p *jsonParser) parseEscapedString(start int) (string, error) {
	var buf strings.Builder
	buf.Write(p.src[start:p.pos])
	for p.pos < len(p.src) {
		c := p.src[p.pos]
		switch {
		case c == '"':
			p.pos++
			return buf.String(), nil
		case c == '\\':
			if err := p.parseEscape(&buf); err != nil {
				return "", err
			}
		case c < 0x20:
			return "", fmt.Errorf("json: unescaped control byte 0x%02x at byte %d", c, p.pos)
		default:
			buf.WriteByte(c)
			p.pos++
		}
	}
	return "", fmt.Errorf("json: unterminated string at byte %d", p.pos)
}

func (p *jsonParser) parseEscape(buf *strings.Builder) error {
	p.pos++ // '\\'
	if p.pos >= len(p.src) {
		return fmt.Errorf("json: unterminated escape at byte %d", p.pos)
	}
	switch c := p.src[p.pos]; c {
	case '"', '\\', '/':
		buf.WriteByte(c)
		p.pos++
	case 'b':
		buf.WriteByte('\b')
		p.pos++
	case 'f':
		buf.WriteByte('\f')
		p.pos++
	case 'n':
		buf.WriteByte('\n')
		p.pos++
	case 'r':
		buf.WriteByte('\r')
		p.pos++
	case 't':
		buf.WriteByte('\t')
		p.pos++
	case 'u':
		return p.parseUnicodeEscape(buf)
	default:
		return fmt.Errorf("json: invalid escape \\%c at byte %d", c, p.pos)
	}
	return nil
}

func (p *jsonParser) parseUnicodeEscape(buf *strings.Builder) error {
	p.pos++ // 'u'
	r1, err := p.readHex4()
	if err != nil {
		return err
	}
	if utf16.IsSurrogate(r1) {
		if len(p.src)-p.pos >= 6 && p.src[p.pos] == '\\' && p.src[p.pos+1] == 'u' {
			saved := p.pos
			p.pos += 2
			r2, err := p.readHex4()
			if err != nil {
				return err
			}
			if dec := utf16.DecodeRune(r1, r2); dec != utf8.RuneError {
				buf.WriteRune(dec)
				return nil
			}
			p.pos = saved
		}
		buf.WriteRune(utf8.RuneError)
		return nil
	}
	buf.WriteRune(r1)
	return nil
}

func (p *jsonParser) readHex4() (rune, error) {
	if len(p.src)-p.pos < 4 {
		return 0, fmt.Errorf("json: truncated unicode escape at byte %d", p.pos)
	}
	v, err := strconv.ParseUint(string(p.src[p.pos:p.pos+4]), 16, 16)
	if err != nil {
		return 0, fmt.Errorf("json: invalid unicode escape at byte %d: %w", p.pos, err)
	}
	p.pos += 4
	return rune(v), nil
}

func (p *jsonParser) parseNumber() (json.Number, error) {
	start := p.pos
	if p.src[p.pos] == '-' {
		p.pos++
	}
	if err := p.scanDigits(true); err != nil {
		return "", err
	}
	if p.pos < len(p.src) && p.src[p.pos] == '.' {
		p.pos++
		if err := p.scanDigits(false); err != nil {
			return "", err
		}
	}
	if p.pos < len(p.src) && (p.src[p.pos] == 'e' || p.src[p.pos] == 'E') {
		p.pos++
		if p.pos < len(p.src) && (p.src[p.pos] == '+' || p.src[p.pos] == '-') {
			p.pos++
		}
		if err := p.scanDigits(false); err != nil {
			return "", err
		}
	}
	return json.Number(p.src[start:p.pos]), nil
}

func (p *jsonParser) scanDigits(integerPart bool) error {
	if p.pos >= len(p.src) || p.src[p.pos] < '0' || p.src[p.pos] > '9' {
		return fmt.Errorf("json: expected digit at byte %d", p.pos)
	}
	if integerPart && p.src[p.pos] == '0' {
		p.pos++
		return nil
	}
	for p.pos < len(p.src) && p.src[p.pos] >= '0' && p.src[p.pos] <= '9' {
		p.pos++
	}
	return nil
}
