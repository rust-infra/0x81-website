import 'storage.dart';

const String _speechKey = 'speech_settings';

class SpeechSettings {
  const SpeechSettings({
    this.provider = 'webspeech',
    this.speechVoice = 'en-US-Neural2-D',
    this.speechZhVoice = 'cmn-CN-Wavenet-A',
    this.speechSpeed = 0.9,
    this.autoPlay = false,
    this.speechModel,
    this.googleKey = '',
    this.googleVoice = 'en-US-Neural2-D',
    this.googleZhVoice = 'cmn-CN-Wavenet-A',
    this.googleLanguage = 'en-US',
    this.elevenLabsKey = '',
    this.elevenLabsVoiceId = 'XB0fDUnXU5powFXDhCwa',
    this.elevenLabsZhVoiceId = 'XB0fDUnXU5powFXDhCwa',
    this.elevenLabsModel = 'eleven_turbo_v2_5',
    this.aliyunKey = '',
    this.aliyunVoice = 'Cherry',
    this.aliyunModel = 'qwen3-tts-flash',
    this.edgeVoice = 'en-US-AriaNeural',
    this.edgeZhVoice = 'zh-CN-XiaoxiaoNeural',
    this.sttProvider = 'system',
    this.googleCloudServiceAccountJson = '',
    this.googleCloudProjectId = '',
    this.googleCloudLocation = 'us-central1',
    this.googleCloudSttModel = 'chirp_3',
    this.googleCloudRecognizer = '_',
    this.geminiApiKey = '',
    this.geminiSttModel = 'gemini-3.8-flash',
    this.cacheEnabled = true,
  });

  final String provider;
  final String speechVoice;
  final String speechZhVoice;
  final double speechSpeed;
  final bool autoPlay;
  final String? speechModel;
  final String googleKey;
  final String googleVoice;
  final String googleZhVoice;
  final String googleLanguage;
  final String elevenLabsKey;
  final String elevenLabsVoiceId;
  final String elevenLabsZhVoiceId;
  final String elevenLabsModel;
  final String aliyunKey;
  final String aliyunVoice;
  final String aliyunModel;
  final String edgeVoice;
  final String edgeZhVoice;
  final String sttProvider;
  final String googleCloudServiceAccountJson;
  final String googleCloudProjectId;
  final String googleCloudLocation;
  final String googleCloudSttModel;
  final String googleCloudRecognizer;
  final String geminiApiKey;
  final String geminiSttModel;
  final bool cacheEnabled;

  static const defaults = SpeechSettings();

  factory SpeechSettings.fromJson(Map<String, dynamic> json) {
    const d = SpeechSettings.defaults;
    double numOr(dynamic value, double fallback) =>
        value is num ? value.toDouble() : double.tryParse('$value') ?? fallback;
    String strOr(dynamic value, String fallback) =>
        value == null ? fallback : value.toString();
    bool boolOr(dynamic value, bool fallback) =>
        value is bool ? value : fallback;
    return SpeechSettings(
      provider: strOr(json['provider'], d.provider),
      speechVoice: strOr(json['speech_voice'], d.speechVoice),
      speechZhVoice: strOr(json['speech_zh_voice'], d.speechZhVoice),
      speechSpeed: numOr(json['speech_speed'], d.speechSpeed),
      autoPlay: boolOr(json['auto_play'], d.autoPlay),
      speechModel: json['speech_model']?.toString(),
      googleKey: strOr(json['googleKey'], d.googleKey),
      googleVoice: strOr(json['googleVoice'], d.googleVoice),
      googleZhVoice: strOr(json['googleZhVoice'], d.googleZhVoice),
      googleLanguage: strOr(json['googleLanguage'], d.googleLanguage),
      elevenLabsKey: strOr(json['elevenLabsKey'], d.elevenLabsKey),
      elevenLabsVoiceId: strOr(json['elevenLabsVoiceId'], d.elevenLabsVoiceId),
      elevenLabsZhVoiceId:
          strOr(json['elevenLabsZhVoiceId'], d.elevenLabsZhVoiceId),
      elevenLabsModel: strOr(json['elevenLabsModel'], d.elevenLabsModel),
      aliyunKey: strOr(json['aliyunKey'], d.aliyunKey),
      aliyunVoice: strOr(json['aliyunVoice'], d.aliyunVoice),
      aliyunModel: () {
        final raw = strOr(json['aliyunModel'], d.aliyunModel);
        return raw == 'qwen-tts' ? d.aliyunModel : raw;
      }(),
      edgeVoice: strOr(json['edgeVoice'], d.edgeVoice),
      edgeZhVoice: strOr(json['edgeZhVoice'], d.edgeZhVoice),
      sttProvider: strOr(json['sttProvider'], d.sttProvider),
      googleCloudServiceAccountJson: strOr(
        json['googleCloudServiceAccountJson'],
        d.googleCloudServiceAccountJson,
      ),
      googleCloudProjectId:
          strOr(json['googleCloudProjectId'], d.googleCloudProjectId),
      googleCloudLocation:
          strOr(json['googleCloudLocation'], d.googleCloudLocation),
      googleCloudSttModel:
          strOr(json['googleCloudSttModel'], d.googleCloudSttModel),
      googleCloudRecognizer:
          strOr(json['googleCloudRecognizer'], d.googleCloudRecognizer),
      geminiApiKey: strOr(json['geminiApiKey'], d.geminiApiKey),
      geminiSttModel: strOr(json['geminiSttModel'], d.geminiSttModel),
      cacheEnabled: boolOr(json['cacheEnabled'], d.cacheEnabled),
    );
  }

  Map<String, dynamic> toJson() => {
        'provider': provider,
        'speech_voice': speechVoice,
        'speech_zh_voice': speechZhVoice,
        'speech_speed': speechSpeed,
        'auto_play': autoPlay,
        if (speechModel != null) 'speech_model': speechModel,
        'googleKey': googleKey,
        'googleVoice': googleVoice,
        'googleZhVoice': googleZhVoice,
        'googleLanguage': googleLanguage,
        'elevenLabsKey': elevenLabsKey,
        'elevenLabsVoiceId': elevenLabsVoiceId,
        'elevenLabsZhVoiceId': elevenLabsZhVoiceId,
        'elevenLabsModel': elevenLabsModel,
        'aliyunKey': aliyunKey,
        'aliyunVoice': aliyunVoice,
        'aliyunModel': aliyunModel,
        'edgeVoice': edgeVoice,
        'edgeZhVoice': edgeZhVoice,
        'sttProvider': sttProvider,
        'googleCloudServiceAccountJson': googleCloudServiceAccountJson,
        'googleCloudProjectId': googleCloudProjectId,
        'googleCloudLocation': googleCloudLocation,
        'googleCloudSttModel': googleCloudSttModel,
        'googleCloudRecognizer': googleCloudRecognizer,
        'geminiApiKey': geminiApiKey,
        'geminiSttModel': geminiSttModel,
        'cacheEnabled': cacheEnabled,
      };

  SpeechSettings copyWith({
    String? provider,
    String? speechVoice,
    String? speechZhVoice,
    double? speechSpeed,
    bool? autoPlay,
    String? speechModel,
    String? googleKey,
    String? googleVoice,
    String? googleZhVoice,
    String? googleLanguage,
    String? elevenLabsKey,
    String? elevenLabsVoiceId,
    String? elevenLabsZhVoiceId,
    String? elevenLabsModel,
    String? aliyunKey,
    String? aliyunVoice,
    String? aliyunModel,
    String? edgeVoice,
    String? edgeZhVoice,
    String? sttProvider,
    String? googleCloudServiceAccountJson,
    String? googleCloudProjectId,
    String? googleCloudLocation,
    String? googleCloudSttModel,
    String? googleCloudRecognizer,
    String? geminiApiKey,
    String? geminiSttModel,
    bool? cacheEnabled,
  }) =>
      SpeechSettings(
        provider: provider ?? this.provider,
        speechVoice: speechVoice ?? this.speechVoice,
        speechZhVoice: speechZhVoice ?? this.speechZhVoice,
        speechSpeed: speechSpeed ?? this.speechSpeed,
        autoPlay: autoPlay ?? this.autoPlay,
        speechModel: speechModel ?? this.speechModel,
        googleKey: googleKey ?? this.googleKey,
        googleVoice: googleVoice ?? this.googleVoice,
        googleZhVoice: googleZhVoice ?? this.googleZhVoice,
        googleLanguage: googleLanguage ?? this.googleLanguage,
        elevenLabsKey: elevenLabsKey ?? this.elevenLabsKey,
        elevenLabsVoiceId: elevenLabsVoiceId ?? this.elevenLabsVoiceId,
        elevenLabsZhVoiceId: elevenLabsZhVoiceId ?? this.elevenLabsZhVoiceId,
        elevenLabsModel: elevenLabsModel ?? this.elevenLabsModel,
        aliyunKey: aliyunKey ?? this.aliyunKey,
        aliyunVoice: aliyunVoice ?? this.aliyunVoice,
        aliyunModel: aliyunModel ?? this.aliyunModel,
        edgeVoice: edgeVoice ?? this.edgeVoice,
        edgeZhVoice: edgeZhVoice ?? this.edgeZhVoice,
        sttProvider: sttProvider ?? this.sttProvider,
        googleCloudServiceAccountJson:
            googleCloudServiceAccountJson ?? this.googleCloudServiceAccountJson,
        googleCloudProjectId: googleCloudProjectId ?? this.googleCloudProjectId,
        googleCloudLocation: googleCloudLocation ?? this.googleCloudLocation,
        googleCloudSttModel: googleCloudSttModel ?? this.googleCloudSttModel,
        googleCloudRecognizer:
            googleCloudRecognizer ?? this.googleCloudRecognizer,
        geminiApiKey: geminiApiKey ?? this.geminiApiKey,
        geminiSttModel: geminiSttModel ?? this.geminiSttModel,
        cacheEnabled: cacheEnabled ?? this.cacheEnabled,
      );
}

class SpeechSettingsStore {
  static Future<SpeechSettings> load() async {
    final raw = await AppStorage.getJson(_speechKey);
    if (raw is Map) {
      final settings = SpeechSettings.fromJson(
        raw.map((k, v) => MapEntry(k.toString(), v)),
      );
      return settings;
    }
    return SpeechSettings.defaults;
  }

  static Future<void> save(SpeechSettings settings) =>
      AppStorage.setJson(_speechKey, settings.toJson());

  static Future<SpeechSettings> reset() async {
    await save(SpeechSettings.defaults);
    return SpeechSettings.defaults;
  }
}
