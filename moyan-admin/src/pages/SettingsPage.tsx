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
import PageHeader from "@/components/PageHeader";
import { collectServiceIssues } from "@/utils/serviceStatus";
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
  Tabs,
  Tag,
  Typography,
  message,
} from "antd";
import { InfoCircleOutlined } from "@ant-design/icons";
import { useEffect, useMemo, useState, type ReactNode } from "react";
import { useSearchParams } from "react-router-dom";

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

function SettingsField({
  label,
  action,
  extra,
  wide = false,
  children,
}: {
  label: string;
  action?: ReactNode;
  extra?: ReactNode;
  wide?: boolean;
  children: ReactNode;
}) {
  return (
    <div className={`settings-field${wide ? " settings-field--wide" : ""}`}>
      <div className="settings-field__label-row">
        <label className="settings-field__label">{label}</label>
        {action}
      </div>
      {children}
      {extra ? <div className="settings-field__extra">{extra}</div> : null}
    </div>
  );
}

function ConfigStatus({
  ok,
  statusText,
  label,
  children,
}: {
  ok: boolean;
  statusText?: string;
  label: ReactNode;
  children?: ReactNode;
}) {
  return (
    <div className="settings-status">
      <div className="settings-status__line">
        <Tag
          color={ok ? "success" : "warning"}
          style={{ marginInlineEnd: 0 }}
        >
          {statusText ?? (ok ? "已配置" : "未配置")}
        </Tag>
        <Typography.Text strong>{label}</Typography.Text>
      </div>
      {children ? <div className="settings-status__meta">{children}</div> : null}
    </div>
  );
}

export default function SettingsPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const rawTab = searchParams.get("tab");
  const activeTab =
    rawTab === "voice" || rawTab === "products" ? rawTab : "llm";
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
  const [sttEnabled, setSttEnabled] = useState(false);
  const [sttProvider, setSttProvider] = useState("aliyun");
  const [sttBaseUrl, setSttBaseUrl] = useState("");
  const [sttModel, setSttModel] = useState("");
  const [sttCustomModel, setSttCustomModel] = useState(false);
  const [sttKey, setSttKey] = useState("");
  const [tts, setTts] = useState<TtsSettings | null>(null);
  const [ttsLoading, setTtsLoading] = useState(true);
  const [ttsSaving, setTtsSaving] = useState(false);
  const [ttsEnabled, setTtsEnabled] = useState(false);
  const [ttsProvider, setTtsProvider] = useState("aliyun");
  const [ttsBaseUrl, setTtsBaseUrl] = useState("");
  const [ttsModel, setTtsModel] = useState("");
  const [ttsCustomModel, setTtsCustomModel] = useState(false);
  const [ttsVoice, setTtsVoice] = useState("Cherry");
  const [ttsKey, setTtsKey] = useState("");

  const serviceIssues = useMemo(
    () =>
      collectServiceIssues({
        llm: settings,
        stt,
        tts,
        podcast,
        rehearse,
      }),
    [settings, stt, tts, podcast, rehearse],
  );
  const allSettingsLoaded = Boolean(
    settings && stt && tts && podcast && rehearse,
  );

  const handleTabChange = (key: string) => {
    const next = new URLSearchParams(searchParams);
    if (key === "llm") {
      next.delete("tab");
    } else {
      next.set("tab", key);
    }
    setSearchParams(next, { replace: true });
  };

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
      setSttEnabled(data.enabled);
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
        enabled: sttEnabled,
      };
      if (sttBaseUrl.trim()) payload.base_url = sttBaseUrl.trim();
      if (sttModel.trim()) payload.model = sttModel.trim();
      if (sttKey.trim()) payload.api_key = sttKey.trim();
      const data = await updateSttSettings(payload);
      setStt(data);
      setSttEnabled(data.enabled);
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
      setSttEnabled(data.enabled);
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
      setTtsEnabled(data.enabled);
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
        enabled: ttsEnabled,
        voice: ttsVoice.trim() || "Cherry",
      };
      if (ttsBaseUrl.trim()) payload.base_url = ttsBaseUrl.trim();
      if (ttsModel.trim()) payload.model = ttsModel.trim();
      if (ttsKey.trim()) payload.api_key = ttsKey.trim();
      const data = await updateTtsSettings(payload);
      setTts(data);
      setTtsEnabled(data.enabled);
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
      setTtsEnabled(data.enabled);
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
    <div className="settings-page">
      <PageHeader
        title="服务设置"
        description="先确认哪些服务没有生效，再只改对应的那一张卡；保存后以状态标签为准。"
        meta={
          !loading && allSettingsLoaded ? (
            serviceIssues.length > 0 ? (
              <Tag color="warning">{serviceIssues.length} 项未生效</Tag>
            ) : (
              <Tag color="success">核心服务均已生效</Tag>
            )
          ) : null
        }
      />

      <Tabs
        className="settings-tabs"
        activeKey={activeTab}
        onChange={handleTabChange}
        items={[
          {
            key: "llm",
            label: "模型",
            forceRender: true,
            children: (
              <div className="settings-panel">
                <div className="settings-hint">
                  <InfoCircleOutlined />
                  <span>
                    <strong>配置一处，双写墨言与职演。</strong>
                    配置 OpenAI 兼容接口（Base URL / API Key / Model）。保存会同时写入墨言与职演——两个服务各管各的库，但产品上只有一份配置。任一侧失败会单独提示，不会静默只写一边。
                  </span>
                </div>
                <Card
                  className="settings-card"
                  title="模型接口"
                  loading={loading}
                  extra={
                    <Tag
                      color={settings?.api_key_set ? "success" : "warning"}
                      style={{ marginInlineEnd: 0 }}
                    >
                      {settings?.api_key_set
                        ? "API Key 已配置"
                        : "API Key 未配置"}
                    </Tag>
                  }
                >
                  <Form form={form} layout="vertical">
                    <div className="settings-field-grid">
                      <Form.Item
                        className="settings-field--wide"
                        name="base_url"
                        label="Base URL"
                        rules={[
                          { required: true, message: "请输入 Base URL" },
                        ]}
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
                      <Form.Item
                        name="temperature"
                        label="Temperature"
                        initialValue={0.3}
                      >
                        <InputNumber
                          min={0}
                          max={2}
                          step={0.1}
                          style={{ width: "100%" }}
                        />
                      </Form.Item>
                      <Form.Item
                        className="settings-field--wide"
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
                    </div>
                    <Space className="settings-actions" wrap>
                      <Button
                        type="primary"
                        loading={saving}
                        onClick={() => void handleSave()}
                      >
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
              </div>
            ),
          },
          {
            key: "voice",
            label: "语音",
            forceRender: true,
            children: (
              <div className="settings-panel">
                <div className="settings-hint">
                  <InfoCircleOutlined />
                  <span>
                    阿里云百炼 API Key 可在 STT / TTS / 模型之间共用；配置保存后还需开启卡片右上角的启用开关才会生效。控制台入口：
                    <Typography.Link
                      href="https://bailian.console.aliyun.com/?apiKey=1"
                      target="_blank"
                      rel="noreferrer"
                    >
                      获取 API Key ↗
                    </Typography.Link>
                  </span>
                </div>
                <div className="settings-grid">
                  <Card
                    className="settings-card"
                    title="语音识别（STT）"
                    loading={sttLoading}
                    extra={
                      <Space size={6}>
                        <Typography.Text type="secondary">启用</Typography.Text>
                        <Switch
                          aria-label="启用语音识别"
                          checked={sttEnabled}
                          onChange={setSttEnabled}
                          disabled={sttLoading}
                          checkedChildren="开"
                          unCheckedChildren="关"
                        />
                      </Space>
                    }
                  >
                    <ConfigStatus
                      ok={!!stt?.configured && !!stt?.enabled}
                      statusText={
                        !stt?.configured
                          ? "未配置"
                          : stt?.enabled
                            ? "已启用"
                            : "已停用"
                      }
                      label={
                        stt?.configured
                          ? `${stt.provider} · ${stt.model}`
                          : "阿里云百炼"
                      }
                    >
                      {stt?.configured ? (
                        <>
                          <div>
                            Key {stt.api_key_masked ?? "***"} · {stt.base_url}
                          </div>
                          <div>
                            {stt.enabled
                              ? "App 的陪练麦克风会通过服务端调用阿里云百炼转写。"
                              : "配置已保存但未启用；开启右上角开关并保存后才会调用服务端。"}
                          </div>
                        </>
                      ) : (
                        <div>
                          未配置时 /api/coach/transcribe 返回 503，陪练麦克风回退到系统识别。请在下方填入阿里云百炼（DashScope）API Key，并开启右上角启用开关。
                        </div>
                      )}
                    </ConfigStatus>
                    <div className="settings-field-grid">
                      <SettingsField label="Provider">
                        <Select
                          aria-label="语音识别 Provider"
                          style={{ width: "100%" }}
                          value={sttProvider}
                          onChange={setSttProvider}
                          options={[
                            {
                              value: "aliyun",
                              label: "阿里云百炼（DashScope）",
                            },
                          ]}
                        />
                      </SettingsField>
                      <SettingsField
                        label="Model"
                        action={
                          <Button
                            type="link"
                            size="small"
                            className="settings-field__action"
                            onClick={() =>
                              setSttCustomModel((prev) => !prev)
                            }
                          >
                            {sttCustomModel ? "从列表选择" : "自定义模型名"}
                          </Button>
                        }
                      >
                        <Select
                          aria-label="语音识别 Model"
                          style={{ width: "100%" }}
                          value={
                            sttCustomModel ? undefined : sttModel || undefined
                          }
                          placeholder="默认 qwen3-asr-flash"
                          onChange={(value) => {
                            setSttCustomModel(false);
                            setSttModel(value ?? "");
                          }}
                          options={sttModelOptions}
                          showSearch
                          optionFilterProp="label"
                        />
                      </SettingsField>
                      {sttCustomModel && (
                        <SettingsField label="自定义模型 ID" wide>
                          <Input
                            aria-label="自定义语音识别模型 ID"
                            placeholder="输入模型 ID（如 qwen3-asr-flash）"
                            value={sttModel}
                            onChange={(e) => setSttModel(e.target.value)}
                          />
                        </SettingsField>
                      )}
                      <SettingsField label="Base URL" wide>
                        <Input
                          aria-label="语音识别 Base URL"
                          placeholder="默认 https://dashscope.aliyuncs.com/compatible-mode/v1"
                          value={sttBaseUrl}
                          onChange={(e) => setSttBaseUrl(e.target.value)}
                        />
                      </SettingsField>
                      <SettingsField label="API Key" wide>
                        <Input.Password
                          aria-label="语音识别 API Key"
                          placeholder={
                            stt?.api_key_set
                              ? "留空保持不变"
                              : "输入阿里云百炼 API Key"
                          }
                          value={sttKey}
                          onChange={(e) => setSttKey(e.target.value)}
                          autoComplete="new-password"
                        />
                      </SettingsField>
                    </div>
                    <Typography.Paragraph
                      type="secondary"
                      className="settings-note"
                    >
                      只列出支持 OpenAI 兼容 <code>/chat/completions</code> +{" "}
                      <code>input_audio</code> 的百炼模型；Paraformer /
                      SenseVoice 等原生协议模型与当前后端请求格式不兼容。
                    </Typography.Paragraph>
                    <Space className="settings-actions" wrap>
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
                  </Card>

                  <Card
                    className="settings-card"
                    title="语音合成（TTS）"
                    loading={ttsLoading}
                    extra={
                      <Space size={6}>
                        <Typography.Text type="secondary">启用</Typography.Text>
                        <Switch
                          aria-label="启用语音合成"
                          checked={ttsEnabled}
                          onChange={setTtsEnabled}
                          disabled={ttsLoading}
                          checkedChildren="开"
                          unCheckedChildren="关"
                        />
                      </Space>
                    }
                  >
                    <ConfigStatus
                      ok={!!tts?.configured && !!tts?.enabled}
                      statusText={
                        !tts?.configured
                          ? "未配置"
                          : tts?.enabled
                            ? "已启用"
                            : "已停用"
                      }
                      label={
                        tts?.configured
                          ? `${tts.provider} · ${tts.model} · ${tts.voice}`
                          : "阿里云百炼"
                      }
                    >
                      {tts?.configured ? (
                        <>
                          <div>
                            Key {tts.api_key_masked ?? "***"} · {tts.base_url}
                          </div>
                          <div>
                            {tts.enabled
                              ? "App 的播客/陪练朗读会通过服务端调用阿里云百炼合成语音。"
                              : "配置已保存但未启用；开启右上角开关并保存后才会调用服务端。"}
                          </div>
                        </>
                      ) : (
                        <div>
                         阿里云百炼未配置或未启用时，默认 /api/coach/tts 返回 503，App 回退到系统朗读；App 内显式选择 Edge 音色无需这里的 Key。请在下方填入阿里云百炼（DashScope）API Key（可与 STT 使用同一个 Key），并开启右上角启用开关。
                        </div>
                      )}
                    </ConfigStatus>
                    <div className="settings-field-grid">
                      <SettingsField label="Provider">
                        <Select
                          aria-label="语音合成 Provider"
                          style={{ width: "100%" }}
                          value={ttsProvider}
                          onChange={setTtsProvider}
                          options={[
                            {
                              value: "aliyun",
                              label: "阿里云百炼（DashScope）",
                            },
                          ]}
                        />
                      </SettingsField>
                      <SettingsField label="音色">
                        <Select
                          aria-label="语音合成音色"
                          style={{ width: "100%" }}
                          value={ttsVoice}
                          onChange={(value) => setTtsVoice(value)}
                          options={ttsVoiceOptions}
                          showSearch
                          optionFilterProp="label"
                        />
                      </SettingsField>
                      <SettingsField
                        label="Model"
                        wide
                        action={
                          <Button
                            type="link"
                            size="small"
                            className="settings-field__action"
                            onClick={() =>
                              setTtsCustomModel((prev) => !prev)
                            }
                          >
                            {ttsCustomModel ? "从列表选择" : "自定义模型名"}
                          </Button>
                        }
                      >
                        <Select
                          aria-label="语音合成 Model"
                          style={{ width: "100%" }}
                          value={
                            ttsCustomModel ? undefined : ttsModel || undefined
                          }
                          placeholder="默认 qwen3-tts-flash"
                          onChange={(value) => {
                            setTtsCustomModel(false);
                            setTtsModel(value ?? "");
                          }}
                          options={ttsModelOptions}
                          showSearch
                          optionFilterProp="label"
                        />
                      </SettingsField>
                      {ttsCustomModel && (
                        <SettingsField label="自定义模型 ID" wide>
                          <Input
                            aria-label="自定义语音合成模型 ID"
                            placeholder="输入模型 ID（如 qwen3-tts-flash）"
                            value={ttsModel}
                            onChange={(e) => setTtsModel(e.target.value)}
                          />
                        </SettingsField>
                      )}
                      <SettingsField label="Base URL" wide>
                        <Input
                          aria-label="语音合成 Base URL"
                          placeholder="默认 https://dashscope.aliyuncs.com/api/v1"
                          value={ttsBaseUrl}
                          onChange={(e) => setTtsBaseUrl(e.target.value)}
                        />
                      </SettingsField>
                      <SettingsField label="API Key" wide>
                        <Input.Password
                          aria-label="语音合成 API Key"
                          placeholder={
                            tts?.api_key_set
                              ? "留空保持不变"
                              : "输入阿里云百炼 API Key"
                          }
                          value={ttsKey}
                          onChange={(e) => setTtsKey(e.target.value)}
                          autoComplete="new-password"
                        />
                      </SettingsField>
                    </div>
                    <Typography.Paragraph
                      type="secondary"
                      className="settings-note"
                    >
                      使用百炼{" "}
                      <code>
                        /api/v1/services/aigc/multimodal-generation/generation
                      </code>
                      ；<code>qwen3-tts-flash-realtime</code> 走 WebSocket，与当前后端不兼容。App 的 Voice 设置里选择 Edge 时直接走 Edge 在线合成，不需要配置此处的 Key。
                    </Typography.Paragraph>
                    <Space className="settings-actions" wrap>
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
                  </Card>
                </div>
              </div>
            ),
          },
          {
            key: "products",
            label: "产品与配额",
            forceRender: true,
            children: (
              <div className="settings-panel">
                <Card
                  className="settings-card"
                  title="播客"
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
                  <div className="settings-toggle-grid">
                    <div className="settings-toggle">
                      <span className="settings-toggle__label">
                        移动端显示播客入口
                      </span>
                      <Switch
                        aria-label="移动端显示播客入口"
                        checked={podcastEnabled}
                        onChange={setPodcastEnabled}
                        checkedChildren="开"
                        unCheckedChildren="关"
                      />
                    </div>
                    <div className="settings-toggle">
                      <span className="settings-toggle__label">
                        Web 端显示播客入口
                      </span>
                      <Switch
                        aria-label="Web 端显示播客入口"
                        checked={podcastWebEnabled}
                        onChange={setPodcastWebEnabled}
                        checkedChildren="开"
                        unCheckedChildren="关"
                      />
                    </div>
                  </div>
                  <div className="settings-field-grid">
                    <SettingsField label="YouTube Data API Key" wide>
                      <Input.Password
                        aria-label="YouTube Data API Key"
                        placeholder={
                          podcast?.youtube_api_key
                            ? "留空保持不变"
                            : "输入 YouTube Data API Key"
                        }
                        value={podcastKey}
                        onChange={(e) => setPodcastKey(e.target.value)}
                        autoComplete="new-password"
                      />
                    </SettingsField>
                  </div>
                  {(podcast?.app_enabled || podcast?.web_enabled) &&
                    !podcast.youtube_api_key && (
                      <Alert
                        type="warning"
                        showIcon
                        message="已开启但未配置 Key，移动端搜索将不可用"
                      />
                    )}
                </Card>

                <div className="settings-grid">
                  <Card className="settings-card" title="AI 陪练">
                    <div className="settings-hint">
                      <InfoCircleOutlined />
                      <span>
                        按用户发言轮次计；填 0 表示不限量，默认 100。超限时接口返回 429，不会调用模型。
                      </span>
                    </div>
                    <Form
                      form={coachForm}
                      layout="vertical"
                      onFinish={handleSaveCoach}
                    >
                      <div className="settings-field-grid">
                        <Form.Item
                          name="daily_turn_limit"
                          label="每日上限（次 / 用户 / 天）"
                          rules={[
                            { required: true, message: "请输入每日上限" },
                          ]}
                        >
                          <InputNumber
                            min={0}
                            max={100000}
                            style={{ width: "100%" }}
                          />
                        </Form.Item>
                        <Form.Item
                          name="enabled"
                          label="启用配额"
                          valuePropName="checked"
                        >
                          <Switch />
                        </Form.Item>
                      </div>
                      <Space className="settings-actions" wrap>
                        <Button
                          type="primary"
                          htmlType="submit"
                          loading={coachSaving}
                        >
                          保存配额设置
                        </Button>
                      </Space>
                    </Form>
                  </Card>

                  <Card className="settings-card" title="职演（Rehearse）">
                    <ConfigStatus
                      ok={!!rehearse?.api_key_set}
                      label={
                        rehearse?.api_key_set
                          ? `LLM · ${rehearse.model}`
                          : "LLM"
                      }
                    >
                      {rehearse?.api_key_set ? (
                        <>
                          <div>
                            Key {rehearse.api_key_masked ?? "***"} ·{" "}
                            {rehearse.base_url}
                          </div>
                          <div>
                            换模型或换 Key 请到「模型」页签，保存会双写到这里。
                          </div>
                        </>
                      ) : (
                        <div>
                          未配置时 /api/rehearse/turn 与 /summary 会返回 503。请到「模型」页签填写并保存——保存会同时写入职演。
                        </div>
                      )}
                    </ConfigStatus>
                    <Form
                      form={rehearseForm}
                      layout="vertical"
                      onFinish={handleSaveRehearse}
                    >
                      <div className="settings-field-grid">
                        <Form.Item
                          name="daily_turn_limit"
                          label="每日上限（轮 / 用户 / 天）"
                          rules={[
                            { required: true, message: "请输入每日上限" },
                          ]}
                        >
                          <InputNumber
                            min={0}
                            max={100000}
                            style={{ width: "100%" }}
                          />
                        </Form.Item>
                        <Form.Item
                          name="enabled"
                          label="启用配额"
                          valuePropName="checked"
                        >
                          <Switch />
                        </Form.Item>
                      </div>
                      <Space className="settings-actions" wrap>
                        <Button
                          type="primary"
                          htmlType="submit"
                          loading={rehearseSaving}
                        >
                          保存职演配额
                        </Button>
                      </Space>
                    </Form>
                  </Card>
                </div>
              </div>
            ),
          },
        ]}
      />
    </div>
  );
}
