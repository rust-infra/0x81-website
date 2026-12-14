package config

import (
	"bufio"
	"fmt"
	"io"
	"os"
	"regexp"
	"strings"
)

// envKeyPattern 是 `.env` 里允许的键名形状（与 POSIX 环境变量一致）。
//
// 不校验的话，`JWT SECRET=...`（空格）会被存成一个永远读不到的键，
// 症状是「明明写了配置，启动还是说 JWT_SECRET 缺失」。
var envKeyPattern = regexp.MustCompile(`^[A-Za-z_][A-Za-z0-9_]*$`)

// LoadDotEnv 从 path 读取 KEY=VALUE 并写入进程环境，返回是否真的读到了文件。
//
// 语义（与 moyan-backend 的 dotenvy 对齐）：
//   - 文件不存在**不是错误**：容器/CI 里只注入真实环境变量，没有 .env 很正常。
//   - **不覆盖已存在的环境变量**：`JWT_SECRET=x go run ./cmd/rehearse` 里的值
//     永远赢过文件里的值。否则线上注入的密钥会被仓库里的开发值静默顶掉。
//   - 格式错误返回带行号的 error。拼错一个键名时，「启动失败」比「配置被忽略、
//     服务带着默认值起来」容易查得多（§7.7 的同类教训）。
//
// 注释只支持整行（以 # 开头），不剥离行尾注释：值里出现 `#` 时静默截断
// 比不支持注释更危险（密码、token 里都可能带 #）。
func LoadDotEnv(path string) (bool, error) {
	file, err := os.Open(path)
	if err != nil {
		if os.IsNotExist(err) {
			return false, nil
		}
		return false, err
	}
	defer file.Close()

	values, err := parseDotEnv(file)
	if err != nil {
		return false, fmt.Errorf("%s: %w", path, err)
	}

	for key, value := range values {
		if _, ok := os.LookupEnv(key); ok {
			continue
		}
		if err := os.Setenv(key, value); err != nil {
			return false, fmt.Errorf("%s: set %s: %w", path, key, err)
		}
	}
	return true, nil
}

// parseDotEnv 解析 KEY=VALUE 行。重复的键以后出现的为准。
func parseDotEnv(r io.Reader) (map[string]string, error) {
	values := make(map[string]string)
	scanner := bufio.NewScanner(r)
	// 默认 64 KiB 上限对一行配置来说足够，但 JWT/证书偶尔会很长，放宽到 1 MiB。
	scanner.Buffer(make([]byte, 0, 64*1024), 1024*1024)

	lineNo := 0
	for scanner.Scan() {
		lineNo++
		line := strings.TrimSpace(scanner.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		line = strings.TrimPrefix(line, "export ")

		eq := strings.IndexByte(line, '=')
		if eq <= 0 {
			return nil, fmt.Errorf("line %d: expected KEY=VALUE", lineNo)
		}
		key := strings.TrimSpace(line[:eq])
		if !envKeyPattern.MatchString(key) {
			return nil, fmt.Errorf("line %d: invalid key %q", lineNo, key)
		}
		value, err := parseDotEnvValue(strings.TrimSpace(line[eq+1:]))
		if err != nil {
			return nil, fmt.Errorf("line %d: %w", lineNo, err)
		}
		values[key] = value
	}
	if err := scanner.Err(); err != nil {
		return nil, err
	}
	return values, nil
}

// parseDotEnvValue 处理裸值、单引号与双引号三种写法。
//
// 双引号里做常见转义；单引号是字面量（与 shell 一致）。裸值保持原样，
// 只去掉首尾空白。
func parseDotEnvValue(raw string) (string, error) {
	if raw == "" {
		return "", nil
	}

	switch raw[0] {
	case '"':
		if len(raw) < 2 || raw[len(raw)-1] != '"' {
			return "", fmt.Errorf("unterminated double-quoted value")
		}
		replacer := strings.NewReplacer(
			`\\`, `\`,
			`\"`, `"`,
			`\n`, "\n",
			`\r`, "\r",
			`\t`, "\t",
		)
		return replacer.Replace(raw[1 : len(raw)-1]), nil
	case '\'':
		if len(raw) < 2 || raw[len(raw)-1] != '\'' {
			return "", fmt.Errorf("unterminated single-quoted value")
		}
		return raw[1 : len(raw)-1], nil
	default:
		return raw, nil
	}
}
