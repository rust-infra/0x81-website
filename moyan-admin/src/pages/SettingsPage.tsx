import {
  getCoachSettings,
  getLlmSettings,
  getPodcastConfig,
  getRehearseSettings,
  getSttSettings,
  getTtsSettings,
  updateCoachSettings,
  updateLlmSettings,
  updatePodcastConfig,
  updateRehearseSettings,
  updateSttSettings,
  updateTtsSettings,
  type CoachSettings,
  type LlmSettings,
  type PodcastConfig,
  type RehearseSettings,
  type SttSettings,
  type TtsSettings,
  type UpdateLlmSettingsInput,
  type UpdateRehearseSettingsInput,
  type UpdateSttSettingsInput,
  type UpdateTtsSettingsInput,
} from "@/api/admin";
import {
  Alert,
  Button,
  Card,
  Form,
  Input,
  InputNumber,
  Select,
  Space,
  Switch,
  Typography,
  message,
} from "antd";
import { useEffect, useMemo, useState } from "react";

/**
 * 阿里云百炼（DashScope）OpenAI 兼容接口下可用的语音识别模型。
 * 只收 `/chat/completions` + `input_audio` 形态的模型；Paraformer 等原生协议
 * 模型（如 paraformer-v2、sensevoice-v1）走 `/api/v1/services/audio/asr`，
 * 与当前后端请求格式不兼容，不放进这个列表。
 */
const STT_MODELS: { value: string; label: string }[] = [
  {
    value: "qwen3-asr-flash",
    label: "qwen3-asr-flash（通义千问 3 ASR Flash · OpenAI 兼容）",
  },
];

/**
 * 阿里云百炼 Qwen3-TTS 的 HTTP 非流式模型。
 * `qwen3-tts-flash-realtime` 走 WebSocket，与当前后端请求方式不兼容，不列入。
 */
const TTS_MODELS: { value: string; label: string }[] = [
  {
    value: "qwen3-tts-flash",
    label: "qwen3-tts-flash（通义千问 3 TTS Flash）",
  },
];

const TTS_VOICES: { value: string; label: string }[] = [
  { value: "Cherry", label: "Cherry（芊悦 · 女声）" },
  { value: "Serena", label: "Serena（苏瑶 · 女声）" },
  { value: "Ethan", label: "Ethan（晨煦 · 男声）" },
  { value: "Chelsie", label: "Chelsie（千雪 · 女声）" },
  { value: "Momo", label: "Momo（茉兔 · 女声）" },
  { value: "Vivian", label: "Vivian（十三 · 女声）" },
  { value: "Jennifer", label: "Jennifer（詹妮弗 · 英文女声）" },
  { value: "Ryan", label: "Ryan（甜茶 · 英文男声）" },
  { value: "Aiden", label: "Aiden（艾登 · 英文男声）" },
  { value: "Andre", label: "Andre（安德雷 · 英文男声）" },
];

export default function SettingsPage() {
  const [form] = Form.useForm<UpdateLlmSettingsInput>();
  const [coachForm] = Form.useForm<CoachSettings>();
  const [rehearseForm] = Form.useForm<UpdateRehearseSettingsInput>();
  const [coachSaving, setCoachSaving] = useState(false);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [settings, setSettings] = useState<LlmSettings | null>(null);
  const [rehearse, setRehearse] = useState<RehearseSettings | null>(null);
  const [rehearseSaving, setRehearseSaving] = useState(false);
  const [podcast, setPodcast] = useState<PodcastConfig | null>(null);
  const [podcastEnabled, setPodcastEnabled] = useState(false);
  const [podcastWebEnabled, setPodcastWebEnabled] = useState(false);
  const [podcastKey, setPodcastKey] = useState("");
  const [podcastSaving, setPodcastSaving] = useState(false);
  const [stt, setStt] = useState<SttSettings | null>(null);
  const [sttLoading, setSttLoading] = useState(true);
  const [sttSaving, setSttSaving] = useState(false);
  const [sttProvider, setSttProvider] = useState("aliyun");
  const [sttBaseUrl, setSttBaseUrl] = useState("");
  const [sttModel, setSttModel] = useState("");
  const [sttCustomModel, setSttCustomModel] = useState(false);
  const [sttKey, setSttKey] = useState("");
  const [tts, setTts] = useState<TtsSettings | null>(null);
  const [ttsLoading, setTtsLoading] = useState(true);
  const [ttsSaving, setTtsSaving] = useState(false);
  const [ttsProvider, setTtsProvider] = useState("aliyun");
  const [ttsBaseUrl, setTtsBaseUrl] = useState("");
  const [ttsModel, setTtsModel] = useState("");
  const [ttsCustomModel, setTtsCustomModel] = useState(false);
  const [ttsVoice, setTtsVoice] = useState("Cherry");
  const [ttsKey, setTtsKey] = useState("");

  const sttModelOptions = useMemo(() => {
    const known = STT_MODELS.some((m) => m.value === sttModel);
    const options = [...STT_MODELS];
    if (sttModel && !known) {
      options.push({ value: sttModel, label: `${sttModel}（自定义）` });
    }
    return options;
  }, [sttModel]);

  const ttsModelOptions = useMemo(() => {
    const known = TTS_MODELS.some((m) => m.value === ttsModel);
    const options = [...TTS_MODELS];
    if (ttsModel && !known) {
      options.push({ value: ttsModel, label: `${ttsModel}（自定义）` });
    }
    return options;
  }, [ttsModel]);

  const ttsVoiceOptions = useMemo(() => {
    const known = TTS_VOICES.some((v) => v.value === ttsVoice);
    const options = [...TTS_VOICES];
    if (ttsVoice && !known) {
      options.push({ value: ttsVoice, label: `${ttsVoice}（自定义）` });
    }
    return options;
  }, [ttsVoice]);

  const load = async () => {
    setLoading(true);
    try {
      const data = await getLlmSettings();
      setSettings(data);
      form.setFieldsValue({
        base_url: data.base_url,
        model: data.model,
        temperature: data.temperature,
        api_key: "",
      });
    } catch (err) {
      message.error(err instanceof Error ? err.message : "加载设置失败");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
    void loadPodcast();
    void loadCoach();
    void loadRehearse();
    void loadStt();
    void loadTts();
  }, []);

  const loadStt = async () => {
    setSttLoading(true);
    try {
      const data = await getSttSettings();
      setStt(data);
      setSttProvider(data.provider || "aliyun");
      setSttBaseUrl(data.base_url || "");
      setSttModel(data.model || "");
      setSttCustomModel(
        !!data.model && !STT_MODELS.some((m) => m.value === data.model),
      );
      setSttKey("");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "加载语音识别设置失败");
    } finally {
      setSttLoading(false);
    }
  };

  const handleSaveStt = async () => {
    setSttSaving(true);
    try {
      const payload: UpdateSttSettingsInput = {
        provider: sttProvider || "aliyun",
      };
      if (sttBaseUrl.trim()) payload.base_url = sttBaseUrl.trim();
      if (sttModel.trim()) payload.model = sttModel.trim();
      if (sttKey.trim()) payload.api_key = sttKey.trim();
      const data = await updateSttSettings(payload);
      setStt(data);
      setSttKey("");
      message.success("语音识别设置已保存");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "保存语音识别设置失败");
    } finally {
      setSttSaving(false);
    }
  };

  const handleClearSttKey = async () => {
    setSttSaving(true);
    try {
      const data = await updateSttSettings({ clear_api_key: true });
      setStt(data);
      message.success("已清除语音识别 Key");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "清除失败");
    } finally {
      setSttSaving(false);
    }
  };

  const loadTts = async () => {
    setTtsLoading(true);
    try {
      const data = await getTtsSettings();
      setTts(data);
      setTtsProvider(data.provider || "aliyun");
      setTtsBaseUrl(data.base_url || "");
      setTtsModel(data.model || "");
      setTtsCustomModel(
        !!data.model && !TTS_MODELS.some((m) => m.value === data.model),
      );
      setTtsVoice(data.voice || "Cherry");
      setTtsKey("");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "加载语音合成设置失败");
    } finally {
      setTtsLoading(false);
    }
  };

  const handleSaveTts = async () => {
    setTtsSaving(true);
    try {
      const payload: UpdateTtsSettingsInput = {
        provider: ttsProvider || "aliyun",
        voice: ttsVoice.trim() || "Cherry",
      };
      if (ttsBaseUrl.trim()) payload.base_url = ttsBaseUrl.trim();
      if (ttsModel.trim()) payload.model = ttsModel.trim();
      if (ttsKey.trim()) payload.api_key = ttsKey.trim();
      const data = await updateTtsSettings(payload);
      setTts(data);
      setTtsKey("");
      message.success("语音合成设置已保存");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "保存语音合成设置失败");
    } finally {
      setTtsSaving(false);
    }
  };

  const handleClearTtsKey = async () => {
    setTtsSaving(true);
    try {
      const data = await updateTtsSettings({ clear_api_key: true });
      setTts(data);
      message.success("已清除语音合成 Key");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "清除失败");
    } finally {
      setTtsSaving(false);
    }
  };

  const loadPodcast = async () => {
    try {
      const data = await getPodcastConfig();
      setPodcast(data);
      setPodcastEnabled(data.app_enabled);
      setPodcastWebEnabled(data.web_enabled);
      setPodcastKey("");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "加载播客配置失败");
    }
  };

  const handleSavePodcast = async () => {
    try {
      setPodcastSaving(true);
      const data = await updatePodcastConfig({
        app_enabled: podcastEnabled === true,
        web_enabled: podcastWebEnabled === true,
        ...(podcastKey.trim() ? { youtube_api_key: podcastKey.trim() } : {}),
      });
      setPodcast(data);
      setPodcastKey("");
      message.success("播客配置已保存");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "保存失败");
    } finally {
      setPodcastSaving(false);
    }
  };

  const loadCoach = async () => {
    try {
      const data = await getCoachSettings();
      coachForm.setFieldsValue(data);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "读取 AI 陪练设置失败");
    }
  };

  const handleSaveCoach = async (values: CoachSettings) => {
    setCoachSaving(true);
    try {
      const saved = await updateCoachSettings(values);
      coachForm.setFieldsValue(saved);
      message.success("AI 陪练设置已保存");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "保存 AI 陪练设置失败");
    } finally {
      setCoachSaving(false);
    }
  };

  const loadRehearse = async () => {
    try {
      const data = await getRehearseSettings();
      setRehearse(data);
      rehearseForm.setFieldsValue({
        daily_turn_limit: data.daily_turn_limit,
        enabled: data.enabled,
      });
    } catch (err) {
      message.error(err instanceof Error ? err.message : "读取职演设置失败");
    }
  };

  const handleSaveRehearse = async () => {
    setRehearseSaving(true);
    try {
      const values = await rehearseForm.validateFields();
      // 只提交配额两项：base_url / model / key 由上面的 LLM 表单统一维护，
      // 这里再放一份就成了「同一件事两个入口」。
      const saved = await updateRehearseSettings({
        daily_turn_limit: values.daily_turn_limit,
        enabled: values.enabled,
      });
      setRehearse(saved);
      message.success("职演配额已保存");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "保存职演配额失败");
    } finally {
      setRehearseSaving(false);
    }
  };

  const handleSave = async () => {
    try {
      const values = await form.validateFields();
      setSaving(true);
      const payload: UpdateLlmSettingsInput = {
        base_url: values.base_url,
        model: values.model,
        temperature: values.temperature,
      };
      if (values.api_key?.trim()) {
        payload.api_key = values.api_key.trim();
      }
      const data = await updateLlmSettings(payload);
      setSettings(data);
      form.setFieldValue("api_key", "");

      // 双写职演（设计稿 §7.3.2：一处编辑、双写）。
      // 职演那份失败**不回滚**墨言——两个库本来就是各管各的——但必须点名
      // 是哪一边失败，否则用户会以为整次保存都没生效。
      try {
        const saved = await updateRehearseSettings({
          base_url: payload.base_url,
          model: payload.model,
          temperature: payload.temperature,
          ...(payload.api_key ? { api_key: payload.api_key } : {}),
        });
        setRehearse(saved);
        message.success("LLM 设置已保存（墨言 + 职演）");
      } catch (err) {
        message.warning(
          `墨言已保存，但职演写入失败：${err instanceof Error ? err.message : "未知错误"}`,
        );
      }
    } catch (err) {
      if (err instanceof Error) {
        message.error(err.message);
      }
    } finally {
      setSaving(false);
    }
  };

  const handleClearKey = async () => {
    setSaving(true);
    try {
      const data = await updateLlmSettings({ clear_api_key: true });
      setSettings(data);
      try {
        const saved = await updateRehearseSettings({ clear_api_key: true });
        setRehearse(saved);
        message.success("已清除 API Key（墨言 + 职演）");
      } catch (err) {
        message.warning(
          `墨言已清除，但职演清除失败：${err instanceof Error ? err.message : "未知错误"}`,
        );
      }
    } catch (err) {
      message.error(err instanceof Error ? err.message : "清除失败");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div>
      <Typography.Title level={3}>设置</Typography.Title>
      <Card
        title="语音识别（STT）"
        loading={sttLoading}
        style={{ maxWidth: 640, marginBottom: 16 }}
      >
        <Alert
          type={stt?.configured ? "success" : "warning"}
          showIcon
          style={{ marginBottom: 16 }}
          message={
            stt?.configured
              ? `语音识别已配置：${stt.provider} · ${stt.model}`
              : "语音识别尚未配置"
          }
          description={
            stt?.configured
              ? `Key ${stt.api_key_masked ?? "***"} · ${stt.base_url}。App 的陪练麦克风会通过服务端调用阿里云百炼转写。`
              : "未配置时 /api/coach/transcribe 返回 503，陪练麦克风回退到系统识别。请在下方填入阿里云百炼（DashScope）API Key。"
          }
        />
        <Alert
          type="info"
          showIcon
          style={{ marginBottom: 16 }}
          message="获取 Key"
          description="阿里云百炼控制台 → API-KEY：https://bailian.console.aliyun.com/?apiKey=1 。同一个 DashScope Key 也可用于阿里云 TTS。"
        />
        <Space direction="vertical" size="middle" style={{ width: "100%" }}>
          <Space align="center">
            <span>Provider</span>
            <Select
              style={{ width: 220 }}
              value={sttProvider}
              onChange={setSttProvider}
              options={[{ value: "aliyun", label: "阿里云百炼（DashScope）" }]}
            />
          </Space>
          <Input
            placeholder="Base URL（默认 https://dashscope.aliyuncs.com/compatible-mode/v1）"
            value={sttBaseUrl}
            onChange={(e) => setSttBaseUrl(e.target.value)}
          />
          <Space align="center" style={{ width: "100%" }}>
            <span style={{ width: 60 }}>Model</span>
            <Select
              style={{ width: 360 }}
              value={sttCustomModel ? undefined : sttModel || undefined}
              placeholder="默认 qwen3-asr-flash"
              onChange={(value) => {
                setSttCustomModel(false);
                setSttModel(value ?? "");
              }}
              options={sttModelOptions}
              showSearch
              optionFilterProp="label"
            />
            <Button
              type="link"
              size="small"
              onClick={() => setSttCustomModel((prev) => !prev)}
            >
              {sttCustomModel ? "从列表选择" : "自定义模型名"}
            </Button>
          </Space>
          {sttCustomModel && (
            <Input
              placeholder="输入模型 ID（如 qwen3-asr-flash）"
              value={sttModel}
              onChange={(e) => setSttModel(e.target.value)}
            />
          )}
          <Typography.Text type="secondary" style={{ fontSize: 12 }}>
            只列出支持 OpenAI 兼容 <code>/chat/completions</code> + <code>input_audio</code> 的百炼模型；
            Paraformer / SenseVoice 等原生协议模型与当前后端请求格式不兼容。
          </Typography.Text>
          <Input.Password
            placeholder={
              stt?.api_key_set
                ? `已配置 ${stt.api_key_masked ?? "***"}（留空保持不变）`
                : "输入阿里云百炼 API Key"
            }
            value={sttKey}
            onChange={(e) => setSttKey(e.target.value)}
            autoComplete="new-password"
          />
          <Space>
            <Button
              type="primary"
              loading={sttSaving}
              onClick={() => void handleSaveStt()}
            >
              保存语音识别
            </Button>
            <Button
              danger
              disabled={!stt?.api_key_set}
              loading={sttSaving}
              onClick={() => void handleClearSttKey()}
            >
              清除 Key
            </Button>
          </Space>
        </Space>
      </Card>

      <Card
        title="语音合成（TTS）"
        loading={ttsLoading}
        style={{ maxWidth: 640, marginBottom: 16 }}
      >
        <Alert
          type={tts?.configured ? "success" : "warning"}
          showIcon
          style={{ marginBottom: 16 }}
          message={
            tts?.configured
              ? `语音合成已配置：${tts.provider} · ${tts.model} · ${tts.voice}`
              : "语音合成尚未配置"
          }
          description={
            tts?.configured
              ? `Key ${tts.api_key_masked ?? "***"} · ${tts.base_url}。App 的播客/陪练朗读会通过服务端调用阿里云百炼合成语音。`
              : "未配置时 /api/coach/tts 返回 503，App 回退到系统朗读。请在下方填入阿里云百炼（DashScope）API Key（可与 STT 使用同一个 Key）。"
          }
        />
        <Alert
          type="info"
          showIcon
          style={{ marginBottom: 16 }}
          message="获取 Key"
          description="阿里云百炼控制台 → API-KEY：https://bailian.console.aliyun.com/?apiKey=1 。同一个 DashScope Key 可用于 STT / TTS / 大模型。"
        />
        <Space direction="vertical" size="middle" style={{ width: "100%" }}>
          <Space align="center">
            <span>Provider</span>
            <Select
              style={{ width: 220 }}
              value={ttsProvider}
              onChange={setTtsProvider}
              options={[{ value: "aliyun", label: "阿里云百炼（DashScope）" }]}
            />
          </Space>
          <Input
            placeholder="Base URL（默认 https://dashscope.aliyuncs.com/api/v1）"
            value={ttsBaseUrl}
            onChange={(e) => setTtsBaseUrl(e.target.value)}
          />
          <Space align="center" style={{ width: "100%" }}>
            <span style={{ width: 60 }}>Model</span>
            <Select
              style={{ width: 360 }}
              value={ttsCustomModel ? undefined : ttsModel || undefined}
              placeholder="默认 qwen3-tts-flash"
              onChange={(value) => {
                setTtsCustomModel(false);
                setTtsModel(value ?? "");
              }}
              options={ttsModelOptions}
              showSearch
              optionFilterProp="label"
            />
            <Button
              type="link"
              size="small"
              onClick={() => setTtsCustomModel((prev) => !prev)}
            >
              {ttsCustomModel ? "从列表选择" : "自定义模型名"}
            </Button>
          </Space>
          {ttsCustomModel && (
            <Input
              placeholder="输入模型 ID（如 qwen3-tts-flash）"
              value={ttsModel}
              onChange={(e) => setTtsModel(e.target.value)}
            />
          )}
          <Space align="center" style={{ width: "100%" }}>
            <span style={{ width: 60 }}>音色</span>
            <Select
              style={{ width: 360 }}
              value={ttsVoice}
              onChange={(value) => setTtsVoice(value)}
              options={ttsVoiceOptions}
              showSearch
              optionFilterProp="label"
            />
          </Space>
          <Typography.Text type="secondary" style={{ fontSize: 12 }}>
            使用百炼 <code>/api/v1/services/aigc/multimodal-generation/generation</code>；
            `qwen3-tts-flash-realtime` 走 WebSocket，与当前后端不兼容。
          </Typography.Text>
          <Input.Password
            placeholder={
              tts?.api_key_set
                ? `已配置 ${tts.api_key_masked ?? "***"}（留空保持不变）`
                : "输入阿里云百炼 API Key"
            }
            value={ttsKey}
            onChange={(e) => setTtsKey(e.target.value)}
            autoComplete="new-password"
          />
          <Space>
            <Button
              type="primary"
              loading={ttsSaving}
              onClick={() => void handleSaveTts()}
            >
              保存语音合成
            </Button>
            <Button
              danger
              disabled={!tts?.api_key_set}
              loading={ttsSaving}
              onClick={() => void handleClearTtsKey()}
            >
              清除 Key
            </Button>
          </Space>
        </Space>
      </Card>

      <Card
        title="播客"
        style={{ maxWidth: 640, marginBottom: 16 }}
        extra={
          <Button
            type="primary"
            loading={podcastSaving}
            onClick={() => void handleSavePodcast()}
          >
            保存播客配置
          </Button>
        }
      >
        <Space direction="vertical" size="middle" style={{ width: "100%" }}>
          <Space align="center">
            <span>移动端显示播客入口</span>
            <Switch
              checked={podcastEnabled}
              onChange={setPodcastEnabled}
              checkedChildren="开"
              unCheckedChildren="关"
            />
          </Space>
          <Space align="center">
            <span>Web 端显示播客入口</span>
            <Switch
              checked={podcastWebEnabled}
              onChange={setPodcastWebEnabled}
              checkedChildren="开"
              unCheckedChildren="关"
            />
          </Space>
          <Input.Password
            placeholder={
              podcast?.youtube_api_key
                ? "已配置（留空保持不变）"
                : "输入 YouTube Data API Key"
            }
            value={podcastKey}
            onChange={(e) => setPodcastKey(e.target.value)}
            autoComplete="new-password"
          />
          {(podcast?.app_enabled || podcast?.web_enabled) && !podcast.youtube_api_key && (
            <Typography.Text type="warning">
              已开启但未配置 Key，移动端搜索将不可用
            </Typography.Text>
          )}
        </Space>
      </Card>
      <Typography.Paragraph type="secondary">
        配置 OpenAI 兼容接口（base_url / api_key / model）。**保存会同时写入墨言与职演**——
        两个服务各管各的库，但产品上只有一份配置。任一侧失败会单独提示，不会静默只写一边。
      </Typography.Paragraph>

      <Card loading={loading} style={{ maxWidth: 640 }}>
        <Form form={form} layout="vertical">
          <Form.Item
            name="base_url"
            label="Base URL"
            rules={[{ required: true, message: "请输入 Base URL" }]}
            extra="例如 https://api.openai.com/v1"
          >
            <Input placeholder="https://api.openai.com/v1" />
          </Form.Item>
          <Form.Item
            name="model"
            label="Model"
            rules={[{ required: true, message: "请输入模型名" }]}
          >
            <Input placeholder="gpt-4o-mini" />
          </Form.Item>
          <Form.Item name="temperature" label="Temperature" initialValue={0.3}>
            <InputNumber min={0} max={2} step={0.1} style={{ width: "100%" }} />
          </Form.Item>
          <Form.Item
            name="api_key"
            label="API Key"
            extra={
              settings?.api_key_set
                ? `已配置：${settings.api_key_masked ?? "***"}（留空则不修改）`
                : "尚未配置 API Key"
            }
          >
            <Input.Password placeholder="sk-..." autoComplete="off" />
          </Form.Item>
          <Space>
            <Button type="primary" loading={saving} onClick={() => void handleSave()}>
              保存
            </Button>
            <Button
              danger
              disabled={!settings?.api_key_set}
              loading={saving}
              onClick={() => void handleClearKey()}
            >
              清除 Key
            </Button>
          </Space>
        </Form>
      </Card>

      <Card title="AI 陪练" style={{ maxWidth: 640, marginTop: 16 }}>
        <Alert
          type="info"
          showIcon
          style={{ marginBottom: 16 }}
          message="每日用量上限"
          description="按用户发言轮次计。填 0 表示不限量；默认 100。超限时接口返回 429，不会调用模型。"
        />
        <Form form={coachForm} layout="vertical" onFinish={handleSaveCoach}>
          <Form.Item
            name="daily_turn_limit"
            label="每日上限（次 / 用户 / 天）"
            rules={[{ required: true, message: "请输入每日上限" }]}
          >
            <InputNumber min={0} max={100000} style={{ width: 200 }} />
          </Form.Item>
          <Form.Item name="enabled" label="启用配额" valuePropName="checked">
            <Switch />
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={coachSaving}>
            保存配额设置
          </Button>
        </Form>
      </Card>
      <Card title="职演（Rehearse）" style={{ maxWidth: 640, marginTop: 16 }}>
        <Alert
          type={rehearse?.api_key_set ? "success" : "warning"}
          showIcon
          style={{ marginBottom: 16 }}
          message={
            rehearse?.api_key_set ? `LLM 已配置：${rehearse.model}` : "LLM 尚未配置"
          }
          description={
            rehearse?.api_key_set
              ? `Key ${rehearse.api_key_masked ?? "***"} · ${rehearse.base_url}。换模型或换 Key 请用上面的 LLM 表单（保存会双写到这里）。`
              : "未配置时 /api/rehearse/turn 与 /summary 会返回 503。请在上面的 LLM 表单里填 Key 并保存——保存会同时写入职演。"
          }
        />
        <Form form={rehearseForm} layout="vertical" onFinish={handleSaveRehearse}>
          <Form.Item
            name="daily_turn_limit"
            label="每日上限（轮 / 用户 / 天）"
            rules={[{ required: true, message: "请输入每日上限" }]}
          >
            <InputNumber min={0} max={100000} style={{ width: 200 }} />
          </Form.Item>
          <Form.Item name="enabled" label="启用配额" valuePropName="checked">
            <Switch />
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={rehearseSaving}>
            保存职演配额
          </Button>
        </Form>
      </Card>
    </div>
  );
}
