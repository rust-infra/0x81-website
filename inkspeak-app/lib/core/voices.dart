import 'speech_settings.dart';

class VoiceOption {
  const VoiceOption({
    required this.id,
    required this.name,
    required this.language,
    this.gender,
  });

  final String id;
  final String name;
  final String language;

  /// `'male'` or `'female'` when the provider labels the voice by gender.
  final String? gender;
}

const elevenLabsVoices = <VoiceOption>[
  VoiceOption(
    id: 'XB0fDUnXU5powFXDhCwa',
    name: 'English Male (Default)',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: '21m00Tcm4TlvDq8ikWAM',
    name: 'Rachel',
    language: 'en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'AZnzlk1XvdvUeBnXmlld',
    name: 'Domi',
    language: 'en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'EXAVITQu4vr4xnSDxMaL',
    name: 'Bella',
    language: 'en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'ErXwobaYiN019PkySvjV',
    name: 'Antoni',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'MF3mGyEYCl7XYWbV9V6O',
    name: 'Elli',
    language: 'en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'TxGEqnHWrfWFTfGW9XjX',
    name: 'Josh',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'VR6AewLTigWG4xSOukaG',
    name: 'Arnold',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'pNInz6obpgDQGcFmaJgB',
    name: 'Adam',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'yoZ06aMxZJJ28mfd3POQ',
    name: 'Sam',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'IKne3meq5aSn9XLyUdCD',
    name: 'Charlie',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'onwK4e9ZLuTAKqWW03F9',
    name: 'Daniel',
    language: 'en',
    gender: 'male',
  ),
];

const googleVoices = <VoiceOption>[
  VoiceOption(
    id: 'en-US-Neural2-D',
    name: 'Neural2-D (Male)',
    language: 'en-US',
    gender: 'male',
  ),
  VoiceOption(
    id: 'en-US-Neural2-F',
    name: 'Neural2-F (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-Neural2-A',
    name: 'Neural2-A (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-Neural2-C',
    name: 'Neural2-C (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-Journey-D',
    name: 'Journey-D (Male)',
    language: 'en-US',
    gender: 'male',
  ),
  VoiceOption(
    id: 'en-US-Journey-F',
    name: 'Journey-F (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-Studio-O',
    name: 'Studio-O (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-Studio-Q',
    name: 'Studio-Q (Male)',
    language: 'en-US',
    gender: 'male',
  ),
  VoiceOption(
    id: 'en-GB-Neural2-B',
    name: 'Neural2-B (Male, British)',
    language: 'en-GB',
    gender: 'male',
  ),
  VoiceOption(
    id: 'en-GB-Neural2-C',
    name: 'Neural2-C (Female, British)',
    language: 'en-GB',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-AU-Neural2-A',
    name: 'Neural2-A (Female, Australian)',
    language: 'en-AU',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-AU-Neural2-B',
    name: 'Neural2-B (Male, Australian)',
    language: 'en-AU',
    gender: 'male',
  ),
];

const googleZhVoices = <VoiceOption>[
  VoiceOption(
    id: 'cmn-CN-Wavenet-A',
    name: 'Wavenet-A (中文女声)',
    language: 'cmn-CN',
    gender: 'female',
  ),
  VoiceOption(
    id: 'cmn-CN-Wavenet-D',
    name: 'Wavenet-D (中文女声)',
    language: 'cmn-CN',
    gender: 'female',
  ),
  VoiceOption(
    id: 'cmn-CN-Wavenet-B',
    name: 'Wavenet-B (中文男声)',
    language: 'cmn-CN',
    gender: 'male',
  ),
  VoiceOption(
    id: 'cmn-CN-Wavenet-C',
    name: 'Wavenet-C (中文男声)',
    language: 'cmn-CN',
    gender: 'male',
  ),
  VoiceOption(
    id: 'cmn-CN-Standard-A',
    name: 'Standard-A (中文女声)',
    language: 'cmn-CN',
    gender: 'female',
  ),
  VoiceOption(
    id: 'cmn-CN-Standard-D',
    name: 'Standard-D (中文女声)',
    language: 'cmn-CN',
    gender: 'female',
  ),
  VoiceOption(
    id: 'cmn-CN-Standard-B',
    name: 'Standard-B (中文男声)',
    language: 'cmn-CN',
    gender: 'male',
  ),
  VoiceOption(
    id: 'cmn-CN-Standard-C',
    name: 'Standard-C (中文男声)',
    language: 'cmn-CN',
    gender: 'male',
  ),
  VoiceOption(
    id: 'cmn-TW-Wavenet-A',
    name: '台湾-Wavenet-A (女声)',
    language: 'cmn-TW',
    gender: 'female',
  ),
  VoiceOption(
    id: 'cmn-TW-Wavenet-B',
    name: '台湾-Wavenet-B (男声)',
    language: 'cmn-TW',
    gender: 'male',
  ),
  VoiceOption(
    id: 'cmn-TW-Wavenet-C',
    name: '台湾-Wavenet-C (男声)',
    language: 'cmn-TW',
    gender: 'male',
  ),
  VoiceOption(
    id: 'yue-HK-Standard-A',
    name: '粤语-Standard-A (女声)',
    language: 'yue-HK',
    gender: 'female',
  ),
  VoiceOption(
    id: 'yue-HK-Standard-C',
    name: '粤语-Standard-C (女声)',
    language: 'yue-HK',
    gender: 'female',
  ),
  VoiceOption(
    id: 'yue-HK-Standard-B',
    name: '粤语-Standard-B (男声)',
    language: 'yue-HK',
    gender: 'male',
  ),
  VoiceOption(
    id: 'yue-HK-Standard-D',
    name: '粤语-Standard-D (男声)',
    language: 'yue-HK',
    gender: 'male',
  ),
];

const aliyunVoices = <VoiceOption>[
  VoiceOption(
    id: 'Cherry',
    name: '芊悦',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Serena',
    name: '苏瑶',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Ethan',
    name: '晨煦',
    language: 'zh/en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Chelsie',
    name: '千雪',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Momo',
    name: '茉兔',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Vivian',
    name: '十三',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Moon',
    name: '月白',
    language: 'zh/en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Kai',
    name: '凯',
    language: 'zh/en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Elias',
    name: '墨讲师',
    language: 'zh/en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Jennifer',
    name: '詹妮弗',
    language: 'en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Ryan',
    name: '甜茶',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Aiden',
    name: '艾登',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Andre',
    name: '安德雷',
    language: 'en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Maia',
    name: '四月',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Neil',
    name: '阿闻',
    language: 'zh/en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Nini',
    name: '邻家妹妹',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Seren',
    name: '小婉',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Mia',
    name: '乖小妹',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Jada',
    name: '上海-阿珍',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Dylan',
    name: '北京-晓东',
    language: 'zh/en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Sunny',
    name: '四川-晴儿',
    language: 'zh/en',
    gender: 'female',
  ),
  VoiceOption(
    id: 'Rocky',
    name: '粤语-阿强',
    language: 'zh/en',
    gender: 'male',
  ),
  VoiceOption(
    id: 'Kiki',
    name: '粤语-阿清',
    language: 'zh/en',
    gender: 'female',
  ),
];

const edgeVoices = <VoiceOption>[
  VoiceOption(
    id: 'en-US-AriaNeural',
    name: 'Aria (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-AndrewNeural',
    name: 'Andrew (Male)',
    language: 'en-US',
    gender: 'male',
  ),
  VoiceOption(
    id: 'en-US-AvaNeural',
    name: 'Ava (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-BrianNeural',
    name: 'Brian (Male)',
    language: 'en-US',
    gender: 'male',
  ),
  VoiceOption(
    id: 'en-US-EmmaNeural',
    name: 'Emma (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-US-GuyNeural',
    name: 'Guy (Male)',
    language: 'en-US',
    gender: 'male',
  ),
  VoiceOption(
    id: 'en-US-JennyNeural',
    name: 'Jenny (Female)',
    language: 'en-US',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-GB-SoniaNeural',
    name: 'Sonia (Female, British)',
    language: 'en-GB',
    gender: 'female',
  ),
  VoiceOption(
    id: 'en-GB-RyanNeural',
    name: 'Ryan (Male, British)',
    language: 'en-GB',
    gender: 'male',
  ),
];

const edgeZhVoices = <VoiceOption>[
  VoiceOption(
    id: 'zh-CN-XiaoxiaoNeural',
    name: '晓晓 (女声)',
    language: 'zh-CN',
    gender: 'female',
  ),
  VoiceOption(
    id: 'zh-CN-XiaoyiNeural',
    name: '晓伊 (女声)',
    language: 'zh-CN',
    gender: 'female',
  ),
  VoiceOption(
    id: 'zh-CN-YunxiNeural',
    name: '云希 (男声)',
    language: 'zh-CN',
    gender: 'male',
  ),
  VoiceOption(
    id: 'zh-CN-YunjianNeural',
    name: '云健 (男声)',
    language: 'zh-CN',
    gender: 'male',
  ),
  VoiceOption(
    id: 'zh-CN-YunyangNeural',
    name: '云扬 (男声)',
    language: 'zh-CN',
    gender: 'male',
  ),
  VoiceOption(
    id: 'zh-CN-liaoning-XiaobeiNeural',
    name: '晓北 (东北女声)',
    language: 'zh-CN',
    gender: 'female',
  ),
  VoiceOption(
    id: 'zh-CN-shaanxi-XiaoniNeural',
    name: '晓妮 (陕西女声)',
    language: 'zh-CN',
    gender: 'female',
  ),
];

List<VoiceOption> voicesForProvider(String? provider, bool zh) {
  switch (provider) {
    case 'google':
      return zh ? googleZhVoices : googleVoices;
    case 'elevenlabs':
      return elevenLabsVoices;
    case 'aliyun':
      return aliyunVoices;
    case 'edge':
      return zh ? edgeZhVoices : edgeVoices;
    default:
      return const [];
  }
}

/// Picks the voice matching [gender] (`'male'` / `'female'`) for the current
/// TTS provider. When the current voice already matches the requested gender,
/// it is reused; otherwise the first matching voice is returned.
String? voiceForGender(
  String? provider, {
  required bool zh,
  String? gender,
  String? currentVoice,
}) {
  if (gender == null || (gender != 'male' && gender != 'female')) {
    return currentVoice;
  }
  final list = voicesForProvider(provider, zh);
  if (list.isEmpty) return currentVoice;
  if (currentVoice != null && currentVoice.isNotEmpty) {
    for (final voice in list) {
      if (voice.id == currentVoice && voice.gender == gender) {
        return currentVoice;
      }
    }
  }
  for (final voice in list) {
    if (voice.gender == gender) return voice.id;
  }
  return currentVoice;
}

String? voiceLabelForId(String? provider, String id) {
  if (id.isEmpty) return null;
  for (final list in [
    elevenLabsVoices,
    googleVoices,
    googleZhVoices,
    aliyunVoices,
    edgeVoices,
    edgeZhVoices,
  ]) {
    for (final voice in list) {
      if (voice.id == id) return voice.name;
    }
  }
  return null;
}

// ---------------------------------------------------------------------------
// VoiceCatalog — the single module that owns TTS provider knowledge:
// which voices each provider offers, how the selected voice is stored in
// [SpeechSettings], each provider's default / fallback voice, credential
// policies, and voice selection by gender or role.
// ---------------------------------------------------------------------------

String _speechVoiceOf(SpeechSettings s, bool zh) =>
    zh ? s.speechZhVoice : s.speechVoice;
SpeechSettings _withSpeechVoice(SpeechSettings s, bool zh, String id) =>
    zh ? s.copyWith(speechZhVoice: id) : s.copyWith(speechVoice: id);

String _googleVoiceOf(SpeechSettings s, bool zh) =>
    zh ? s.googleZhVoice : s.googleVoice;
SpeechSettings _withGoogleVoice(SpeechSettings s, bool zh, String id) =>
    zh ? s.copyWith(googleZhVoice: id) : s.copyWith(googleVoice: id);

String _elevenVoiceOf(SpeechSettings s, bool zh) =>
    zh ? s.elevenLabsZhVoiceId : s.elevenLabsVoiceId;
SpeechSettings _withElevenVoice(SpeechSettings s, bool zh, String id) => zh
    ? s.copyWith(elevenLabsZhVoiceId: id)
    : s.copyWith(elevenLabsVoiceId: id);

String _aliyunVoiceOf(SpeechSettings s, bool zh) => s.aliyunVoice;
SpeechSettings _withAliyunVoice(SpeechSettings s, bool zh, String id) =>
    s.copyWith(aliyunVoice: id);

String _edgeVoiceOf(SpeechSettings s, bool zh) =>
    zh ? s.edgeZhVoice : s.edgeVoice;
SpeechSettings _withEdgeVoice(SpeechSettings s, bool zh, String id) =>
    zh ? s.copyWith(edgeZhVoice: id) : s.copyWith(edgeVoice: id);

String _noCredential(SpeechSettings s) => '';
SpeechSettings _withNoCredential(SpeechSettings s, String value) => s;

List<VoiceOption> _googleVoiceList(bool zh) =>
    zh ? googleZhVoices : googleVoices;
List<VoiceOption> _elevenVoiceList(bool zh) => elevenLabsVoices;
List<VoiceOption> _aliyunVoiceList(bool zh) => aliyunVoices;
List<VoiceOption> _edgeVoiceList(bool zh) => zh ? edgeZhVoices : edgeVoices;
List<VoiceOption> _noVoices(bool zh) => const [];

String _googleCredentialOf(SpeechSettings s) => s.googleKey;
SpeechSettings _withGoogleCredential(SpeechSettings s, String value) =>
    s.copyWith(googleKey: value);
String _elevenCredentialOf(SpeechSettings s) => s.elevenLabsKey;
SpeechSettings _withElevenCredential(SpeechSettings s, String value) =>
    s.copyWith(elevenLabsKey: value);
String _aliyunCredentialOf(SpeechSettings s) => s.aliyunKey;
SpeechSettings _withAliyunCredential(SpeechSettings s, String value) =>
    s.copyWith(aliyunKey: value);

/// One TTS provider's catalogue entry. Callers consume only the small
/// [VoiceCatalog] interface; the spec shape stays internal.
class TtsProviderSpec {
  const TtsProviderSpec({
    required this.id,
    required this.labelKey,
    required this.voices,
    required this.readVoice,
    required this.writeVoice,
    required this.defaultEnVoice,
    required this.defaultZhVoice,
    required this.credentialOf,
    required this.withCredential,
    this.zhFallsBackToEn = false,
    this.showsEnVoice = true,
    this.showsZhVoice = true,
    this.needsCredential = true,
    this.requiresClientCredential = true,
    this.serverManaged = false,
  });

  final String id;
  final String labelKey;
  final List<VoiceOption> Function(bool zh) voices;
  final String Function(SpeechSettings speech, bool zh) readVoice;
  final SpeechSettings Function(SpeechSettings speech, bool zh, String voiceId)
      writeVoice;
  final String defaultEnVoice;
  final String defaultZhVoice;
  final String Function(SpeechSettings speech) credentialOf;
  final SpeechSettings Function(SpeechSettings speech, String value)
      withCredential;

  /// Whether an empty zh voice falls back to the en voice before the default.
  final bool zhFallsBackToEn;
  final bool showsEnVoice;
  final bool showsZhVoice;
  final bool needsCredential;
  final bool requiresClientCredential;
  final bool serverManaged;
}

const _webspeechSpec = TtsProviderSpec(
  id: 'webspeech',
  labelKey: 'segSystem',
  voices: _noVoices,
  readVoice: _speechVoiceOf,
  writeVoice: _withSpeechVoice,
  defaultEnVoice: 'en-US-Neural2-D',
  defaultZhVoice: 'cmn-CN-Wavenet-A',
  credentialOf: _noCredential,
  withCredential: _withNoCredential,
  needsCredential: false,
  requiresClientCredential: false,
);

const _googleSpec = TtsProviderSpec(
  id: 'google',
  labelKey: 'segGoogle',
  voices: _googleVoiceList,
  readVoice: _googleVoiceOf,
  writeVoice: _withGoogleVoice,
  defaultEnVoice: 'en-US-Neural2-D',
  defaultZhVoice: 'cmn-CN-Wavenet-A',
  credentialOf: _googleCredentialOf,
  withCredential: _withGoogleCredential,
);

const _elevenLabsSpec = TtsProviderSpec(
  id: 'elevenlabs',
  labelKey: 'segElevenLabs',
  voices: _elevenVoiceList,
  readVoice: _elevenVoiceOf,
  writeVoice: _withElevenVoice,
  defaultEnVoice: 'XB0fDUnXU5powFXDhCwa',
  defaultZhVoice: 'XB0fDUnXU5powFXDhCwa',
  credentialOf: _elevenCredentialOf,
  withCredential: _withElevenCredential,
  zhFallsBackToEn: true,
);

const _aliyunSpec = TtsProviderSpec(
  id: 'aliyun',
  labelKey: 'segAliyun',
  voices: _aliyunVoiceList,
  readVoice: _aliyunVoiceOf,
  writeVoice: _withAliyunVoice,
  defaultEnVoice: 'Cherry',
  defaultZhVoice: 'Cherry',
  credentialOf: _aliyunCredentialOf,
  withCredential: _withAliyunCredential,
  showsEnVoice: false,
  showsZhVoice: true,
  serverManaged: true,
);

const _edgeSpec = TtsProviderSpec(
  id: 'edge',
  labelKey: 'segEdge',
  voices: _edgeVoiceList,
  readVoice: _edgeVoiceOf,
  writeVoice: _withEdgeVoice,
  defaultEnVoice: 'en-US-AriaNeural',
  defaultZhVoice: 'zh-CN-XiaoxiaoNeural',
  credentialOf: _noCredential,
  withCredential: _withNoCredential,
  needsCredential: false,
  requiresClientCredential: false,
);

/// Hints used to pick a system voice by gender/role when the provider is
/// `webspeech` (the OS voices expose no structured gender field).
const kMaleVoiceHints = <String>[
  'alex',
  'daniel',
  'aaron',
  'david',
  'james',
  'rishi',
  'male',
  'fred',
  'thomas',
];
const kFemaleVoiceHints = <String>[
  'samantha',
  'karen',
  'zira',
  'tessa',
  'victoria',
  'moira',
  'susan',
  'female',
  'ting',
  'mei',
];
const kPodcastCoachVoiceHints = <String>[
  'alex',
  'daniel',
  'aaron',
  'david',
  'james',
  'rishi',
  'male',
  'fred',
];
const kPodcastLearnerVoiceHints = <String>[
  'samantha',
  'karen',
  'zira',
  'tessa',
  'victoria',
  'moira',
  'susan',
  'female',
];

/// Deep module for TTS provider capabilities and voice selection.
///
/// Callers ask the catalog instead of switching on `provider` themselves:
/// [voices], [currentVoice], [setVoice], [synthVoice], [genderVoice],
/// [optionsFor], [voiceName], [ttsCredentialMissing], [chooseByHints].
class VoiceCatalog {
  VoiceCatalog._();

  static const List<TtsProviderSpec> providers = [
    _webspeechSpec,
    _googleSpec,
    _elevenLabsSpec,
    _aliyunSpec,
    _edgeSpec,
  ];

  static TtsProviderSpec? specOf(String? provider) {
    for (final spec in providers) {
      if (spec.id == provider) return spec;
    }
    return null;
  }

  static bool isKnown(String? provider) => specOf(provider) != null;

  static bool isSystem(String? provider) => provider == 'webspeech';

  /// Server-backed providers expose an async synth endpoint that benefits
  /// from prefetching the next sentence.
  static bool supportsPrefetch(String? provider) =>
      provider == 'aliyun' || provider == 'edge';

  static List<String> get providerIds =>
      providers.map((spec) => spec.id).toList(growable: false);

  static List<VoiceOption> voices(String? provider, bool zh) =>
      specOf(provider)?.voices(zh) ?? const [];

  static String currentVoice(
    String? provider,
    SpeechSettings speech,
    bool zh,
  ) =>
      specOf(provider)?.readVoice(speech, zh) ??
      (isSystem(provider) ? _speechVoiceOf(speech, zh) : '');

  static SpeechSettings setVoice(
    String? provider,
    SpeechSettings speech,
    bool zh,
    String voiceId,
  ) {
    final spec = specOf(provider);
    if (spec != null) return spec.writeVoice(speech, zh, voiceId);
    return _withSpeechVoice(speech, zh, voiceId);
  }

  static String defaultVoice(String? provider, bool zh) {
    final spec = specOf(provider);
    if (spec == null) return '';
    return zh ? spec.defaultZhVoice : spec.defaultEnVoice;
  }

  /// The voice actually sent to a provider's synthesis endpoint: an explicit
  /// override wins, then the stored voice, then the provider default.
  static String synthVoice(
    SpeechSettings speech,
    bool zh, {
    String? override,
  }) {
    final explicit = override?.trim() ?? '';
    if (explicit.isNotEmpty) return explicit;
    final spec = specOf(speech.provider);
    if (spec == null) return '';
    final stored = spec.readVoice(speech, zh).trim();
    if (stored.isNotEmpty) return stored;
    if (zh && spec.zhFallsBackToEn) {
      final en = spec.readVoice(speech, false).trim();
      if (en.isNotEmpty) return en;
    }
    return zh ? spec.defaultZhVoice : spec.defaultEnVoice;
  }

  /// Voice override for a coach gender request, or null when the provider is
  /// `webspeech` (system voices are resolved separately) or gender is unset.
  static String? genderVoice(
    SpeechSettings speech, {
    required bool zh,
    String? gender,
  }) {
    if (gender != 'male' && gender != 'female') return null;
    final spec = specOf(speech.provider);
    if (spec == null || spec.voices(zh).isEmpty) return null;
    return voiceForGender(
      spec.id,
      zh: zh,
      gender: gender,
      currentVoice: spec.readVoice(speech, zh),
    );
  }

  static bool showsEnVoice(String? provider) =>
      specOf(provider)?.showsEnVoice ?? false;

  static bool showsZhVoice(String? provider) =>
      specOf(provider)?.showsZhVoice ?? false;

  static bool needsCredential(String? provider) =>
      specOf(provider)?.needsCredential ?? false;

  static bool isServerManaged(String? provider) =>
      specOf(provider)?.serverManaged ?? false;

  static bool requiresClientCredential(String? provider) =>
      specOf(provider)?.requiresClientCredential ?? false;

  static bool hasClientCredential(SpeechSettings speech) {
    final spec = specOf(speech.provider);
    return spec != null && spec.credentialOf(speech).trim().isNotEmpty;
  }

  static String ttsCredential(SpeechSettings speech) {
    final spec = specOf(speech.provider);
    if (spec != null) return spec.credentialOf(speech);
    return '';
  }

  static SpeechSettings withTtsCredential(
    SpeechSettings speech,
    String value,
  ) {
    final spec = specOf(speech.provider);
    if (spec != null) return spec.withCredential(speech, value);
    return speech;
  }

  /// Whether the provider's credential row should show the "not configured"
  /// state.
  static bool ttsCredentialMissing(
    SpeechSettings speech, {
    bool serverConfigured = false,
  }) {
    final spec = specOf(speech.provider);
    if (spec == null || !spec.needsCredential) return false;
    if (spec.serverManaged && serverConfigured) return false;
    return spec.credentialOf(speech).trim().isEmpty;
  }

  static bool ttsServerManaged(
    String? provider, {
    bool serverConfigured = false,
  }) {
    final spec = specOf(provider);
    return spec != null && spec.serverManaged && serverConfigured;
  }

  static List<VoiceOption> filterSystemVoices(
    List<VoiceOption> voices,
    bool zh,
  ) {
    final pattern = RegExp(r'zh|cmn|yue');
    return voices.where((voice) {
      final matches = pattern.hasMatch(voice.language.toLowerCase());
      return zh ? matches : !matches;
    }).toList();
  }

  /// Voice options shown in the picker for the current speech settings.
  static List<VoiceOption> optionsFor(
    SpeechSettings speech,
    bool zh, {
    List<VoiceOption> systemVoices = const [],
  }) {
    if (isSystem(speech.provider)) {
      return filterSystemVoices(systemVoices, zh);
    }
    return voices(speech.provider, zh);
  }

  static String voiceName(
    SpeechSettings speech,
    bool zh,
    String id, {
    List<VoiceOption> systemVoices = const [],
  }) {
    if (id.isEmpty) return '—';
    for (final voice in optionsFor(speech, zh, systemVoices: systemVoices)) {
      if (voice.id == id) return voice.name;
    }
    return id;
  }

  /// Shared selection policy for OS (system) voices: keep the preferred voice
  /// when it is not excluded, otherwise pick the first voice matching a name
  /// hint, otherwise the first remaining voice.
  static VoiceOption? chooseByHints(
    List<VoiceOption> voices, {
    String? preferredId,
    List<String> hints = const [],
    String? avoidId,
  }) {
    if (preferredId != null && preferredId.isNotEmpty) {
      for (final voice in voices) {
        if (voice.id == preferredId && voice.id != avoidId) return voice;
      }
    }
    for (final hint in hints) {
      for (final voice in voices) {
        if (voice.id != avoidId && voice.name.toLowerCase().contains(hint)) {
          return voice;
        }
      }
    }
    for (final voice in voices) {
      if (voice.id != avoidId) return voice;
    }
    return voices.isEmpty ? null : voices.first;
  }
}
