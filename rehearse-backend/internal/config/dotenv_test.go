package config

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/stretchr/testify/require"
)

func TestParseDotEnv(t *testing.T) {
	tests := []struct {
		name string
		in   string
		want map[string]string
	}{
		{
			name: "裸值",
			in:   "PORT=4324\nDATABASE_URL=sqlite:./data/rehearse.db",
			want: map[string]string{
				"PORT":         "4324",
				"DATABASE_URL": "sqlite:./data/rehearse.db",
			},
		},
		{
			name: "空行与整行注释",
			in:   "# 顶部注释\n\nJWT_SECRET=abc\n   # 缩进注释\n",
			want: map[string]string{"JWT_SECRET": "abc"},
		},
		{
			name: "export 前缀与键两侧空白",
			in:   "export PORT=4324\n  ADMIN_TOKEN = t0ken  ",
			want: map[string]string{"PORT": "4324", "ADMIN_TOKEN": "t0ken"},
		},
		{
			name: "单引号是字面量",
			in:   `PASSWORD='pa$$ #word'`,
			want: map[string]string{"PASSWORD": "pa$$ #word"},
		},
		{
			name: "双引号支持转义",
			in:   `LINE="a\nb"` + "\n" + `QUOTE="say \"hi\""` + "\n" + `SLASH="c:\\tmp"`,
			want: map[string]string{"LINE": "a\nb", "QUOTE": `say "hi"`, "SLASH": `c:\tmp`},
		},
		{
			name: "空值",
			in:   "REHEARSE_LLM_API_KEY=\nEMPTY=\"\"",
			want: map[string]string{"REHEARSE_LLM_API_KEY": "", "EMPTY": ""},
		},
		{
			name: "重复键以后出现的为准",
			in:   "PORT=1\nPORT=2",
			want: map[string]string{"PORT": "2"},
		},
		{
			name: "值里的井号不当作行尾注释",
			in:   "URL=https://example.com/a#b",
			want: map[string]string{"URL": "https://example.com/a#b"},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got, err := parseDotEnv(strings.NewReader(tt.in))
			require.NoError(t, err)
			require.Equal(t, tt.want, got)
		})
	}
}

func TestParseDotEnvErrors(t *testing.T) {
	tests := []struct {
		name    string
		in      string
		wantErr string
	}{
		{name: "缺等号", in: "JWT_SECRET", wantErr: "line 1: expected KEY=VALUE"},
		{name: "空键", in: "=value", wantErr: "line 1: expected KEY=VALUE"},
		{name: "非法键", in: "JWT SECRET=x", wantErr: "line 1: invalid key"},
		{name: "键以数字开头", in: "1PORT=4324", wantErr: "line 1: invalid key"},
		{name: "双引号未闭合", in: `A="x`, wantErr: "unterminated double-quoted value"},
		{name: "单引号未闭合", in: `A='x`, wantErr: "unterminated single-quoted value"},
		{name: "错误带行号", in: "A=1\n\nB", wantErr: "line 3: expected KEY=VALUE"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			_, err := parseDotEnv(strings.NewReader(tt.in))
			require.Error(t, err)
			require.Contains(t, err.Error(), tt.wantErr)
		})
	}
}

func TestLoadDotEnv(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, ".env")
	require.NoError(t, os.WriteFile(path, []byte(
		"REHEARSE_TEST_DOTENV_FROM_FILE=file\n"+
			"REHEARSE_TEST_DOTENV_PRESET=file\n",
	), 0o600))

	// 真实环境变量必须赢过文件。
	t.Setenv("REHEARSE_TEST_DOTENV_PRESET", "env")
	t.Cleanup(func() { os.Unsetenv("REHEARSE_TEST_DOTENV_FROM_FILE") })

	loaded, err := LoadDotEnv(path)
	require.NoError(t, err)
	require.True(t, loaded, "文件存在时应返回 true")

	require.Equal(t, "file", os.Getenv("REHEARSE_TEST_DOTENV_FROM_FILE"))
	require.Equal(t, "env", os.Getenv("REHEARSE_TEST_DOTENV_PRESET"), "已存在的环境变量不能被覆盖")
}

func TestLoadDotEnvMissingFile(t *testing.T) {
	loaded, err := LoadDotEnv(filepath.Join(t.TempDir(), ".env"))
	require.NoError(t, err, "缺文件不是错误：容器/CI 只注入环境变量")
	require.False(t, loaded)
}

func TestLoadDotEnvReportsFileAndLine(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, ".env")
	require.NoError(t, os.WriteFile(path, []byte("PORT=4324\nBROKEN\n"), 0o600))

	_, err := LoadDotEnv(path)
	require.Error(t, err)
	require.Contains(t, err.Error(), path)
	require.Contains(t, err.Error(), "line 2")
}
