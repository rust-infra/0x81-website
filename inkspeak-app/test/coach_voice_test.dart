import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/speech_settings.dart';
import 'package:inkspeak_app/core/voices.dart';

void main() {
  test('CoachPrefs defaults coachVoice to global and round-trips it', () {
    const prefs = CoachPrefs();
    expect(prefs.coachVoice, 'global');
    expect(prefs.toJson()['coach_voice'], 'global');

    final parsed = CoachPrefs.fromJson({
      'default_mode': 'immersion',
      'accent_preference': 'en-GB',
      'auto_play': false,
      'coach_voice': 'female',
    });
    expect(parsed.coachVoice, 'female');
    expect(parsed.copyWith(coachVoice: 'male').coachVoice, 'male');
  });

  test('voiceForGender picks a matching voice per provider and keeps matches',
      () {
    expect(
      voiceForGender('aliyun',
          zh: false, gender: 'male', currentVoice: 'Cherry'),
      'Ethan',
    );
    expect(
      voiceForGender('aliyun',
          zh: false, gender: 'female', currentVoice: 'Ethan'),
      'Cherry',
    );
    expect(
      voiceForGender('google',
          zh: false, gender: 'male', currentVoice: 'en-US-Neural2-F'),
      'en-US-Neural2-D',
    );
    expect(
      voiceForGender('elevenlabs',
          zh: false, gender: 'female', currentVoice: 'Adam'),
      '21m00Tcm4TlvDq8ikWAM',
    );
    // Already matching: keep the user's current voice.
    expect(
      voiceForGender('aliyun', zh: false, gender: 'male', currentVoice: 'Ryan'),
      'Ryan',
    );
    // Global or unknown gender: leave the voice untouched.
    expect(
      voiceForGender('aliyun', zh: false, gender: null, currentVoice: 'Cherry'),
      'Cherry',
    );
    expect(
      voiceForGender('aliyun',
          zh: false, gender: 'unknown', currentVoice: 'Cherry'),
      'Cherry',
    );
  });

  test('every provider has at least one male and one female voice', () {
    final providers = <(String, List<VoiceOption>)>[
      ('google', googleVoices),
      ('googleZh', googleZhVoices),
      ('elevenlabs', elevenLabsVoices),
      ('aliyun', aliyunVoices),
      ('edge', edgeVoices),
      ('edgeZh', edgeZhVoices),
    ];
    for (final (label, voices) in providers) {
      final genders = voices.map((voice) => voice.gender).toSet();
      expect(genders.contains('male'), isTrue, reason: label);
      expect(genders.contains('female'), isTrue, reason: label);
    }
  });

  group('VoiceCatalog', () {
    test('voice read/write round-trips per provider and language', () {
      const base = SpeechSettings();
      expect(
          VoiceCatalog.currentVoice('google', base, false), 'en-US-Neural2-D');
      expect(
          VoiceCatalog.currentVoice('google', base, true), 'cmn-CN-Wavenet-A');
      expect(VoiceCatalog.currentVoice('aliyun', base, false), 'Cherry');
      expect(VoiceCatalog.currentVoice('elevenlabs', base, false),
          'XB0fDUnXU5powFXDhCwa');
      expect(VoiceCatalog.currentVoice('webspeech', base, true),
          'cmn-CN-Wavenet-A');

      final google =
          VoiceCatalog.setVoice('google', base, false, 'en-US-Neural2-F');
      expect(google.googleVoice, 'en-US-Neural2-F');
      final googleZh =
          VoiceCatalog.setVoice('google', base, true, 'cmn-CN-Wavenet-B');
      expect(googleZh.googleZhVoice, 'cmn-CN-Wavenet-B');
      final eleven = VoiceCatalog.setVoice(
          'elevenlabs', base, false, 'TxGEqnHWrfWFTfGW9XjX');
      expect(eleven.elevenLabsVoiceId, 'TxGEqnHWrfWFTfGW9XjX');
      final aliyun = VoiceCatalog.setVoice('aliyun', base, true, 'Ethan');
      expect(aliyun.aliyunVoice, 'Ethan');
      final system =
          VoiceCatalog.setVoice('webspeech', base, true, 'zh-CN-Ting');
      expect(system.speechZhVoice, 'zh-CN-Ting');
    });

    test('synthVoice resolves override, stored, fallback and default', () {
      const base = SpeechSettings(provider: 'aliyun');
      expect(VoiceCatalog.synthVoice(base, false), 'Cherry');
      expect(
        VoiceCatalog.synthVoice(base.copyWith(aliyunVoice: 'Ethan'), false),
        'Ethan',
      );
      expect(
        VoiceCatalog.synthVoice(base, false, override: 'Ryan'),
        'Ryan',
      );

      const google = SpeechSettings(provider: 'google');
      expect(VoiceCatalog.synthVoice(google, false), 'en-US-Neural2-D');
      expect(VoiceCatalog.synthVoice(google, true), 'cmn-CN-Wavenet-A');

      // ElevenLabs zh falls back to the en voice before the default.
      const eleven = SpeechSettings(
        provider: 'elevenlabs',
        elevenLabsVoiceId: 'TX123',
        elevenLabsZhVoiceId: '',
      );
      expect(VoiceCatalog.synthVoice(eleven, true), 'TX123');
    });

    test('genderVoice picks by gender for cloud providers, null for system',
        () {
      const base = SpeechSettings(provider: 'aliyun');
      expect(
          VoiceCatalog.genderVoice(base, zh: false, gender: 'male'), 'Ethan');
      expect(VoiceCatalog.genderVoice(base, zh: false, gender: 'female'),
          'Cherry');
      expect(VoiceCatalog.genderVoice(base, zh: false, gender: null), isNull);
      expect(
          VoiceCatalog.genderVoice(base, zh: false, gender: 'other'), isNull);

      const system = SpeechSettings(provider: 'webspeech');
      expect(
          VoiceCatalog.genderVoice(system, zh: false, gender: 'male'), isNull);

      const google = SpeechSettings(provider: 'google');
      expect(VoiceCatalog.genderVoice(google, zh: false, gender: 'female'),
          'en-US-Neural2-F');
    });

    test('credential policies match each provider', () {
      const google = SpeechSettings(provider: 'google');
      expect(VoiceCatalog.needsCredential('google'), isTrue);
      expect(VoiceCatalog.ttsCredentialMissing(google), isTrue);
      expect(
        VoiceCatalog.ttsCredentialMissing(google.copyWith(googleKey: 'abc')),
        isFalse,
      );
      expect(VoiceCatalog.needsCredential('webspeech'), isFalse);

      const aliyun = SpeechSettings(provider: 'aliyun');
      expect(VoiceCatalog.ttsCredentialMissing(aliyun), isTrue);
      expect(
        VoiceCatalog.ttsCredentialMissing(aliyun, serverConfigured: true),
        isFalse,
      );
      expect(
        VoiceCatalog.ttsServerManaged('aliyun', serverConfigured: true),
        isTrue,
      );
      expect(
        VoiceCatalog.ttsServerManaged('google', serverConfigured: true),
        isFalse,
      );

      final updated = VoiceCatalog.withTtsCredential(aliyun, 'sk-123');
      expect(updated.aliyunKey, 'sk-123');
      expect(VoiceCatalog.ttsCredential(updated), 'sk-123');

      expect(VoiceCatalog.showsEnVoice('aliyun'), isFalse);
      expect(VoiceCatalog.showsZhVoice('aliyun'), isTrue);
      expect(VoiceCatalog.showsEnVoice('google'), isTrue);
      expect(VoiceCatalog.showsZhVoice('webspeech'), isTrue);
      expect(VoiceCatalog.isSystem('webspeech'), isTrue);
      expect(VoiceCatalog.supportsPrefetch('aliyun'), isTrue);
      expect(VoiceCatalog.supportsPrefetch('edge'), isTrue);
      expect(VoiceCatalog.supportsPrefetch('google'), isFalse);

      const edge = SpeechSettings(provider: 'edge');
      expect(VoiceCatalog.needsCredential('edge'), isFalse);
      expect(VoiceCatalog.ttsCredentialMissing(edge), isFalse);
      expect(VoiceCatalog.currentVoice('edge', edge, false),
          'en-US-AriaNeural');
      expect(VoiceCatalog.currentVoice('edge', edge, true),
          'zh-CN-XiaoxiaoNeural');
      expect(
        VoiceCatalog.setVoice('edge', edge, false, 'en-US-AndrewNeural')
            .edgeVoice,
        'en-US-AndrewNeural',
      );
      expect(
        VoiceCatalog.setVoice('edge', edge, true, 'zh-CN-YunxiNeural')
            .edgeZhVoice,
        'zh-CN-YunxiNeural',
      );
      expect(
        VoiceCatalog.genderVoice(edge, zh: false, gender: 'male'),
        'en-US-AndrewNeural',
      );
    });

    test('optionsFor filters system voices and lists cloud voices', () {
      const system = SpeechSettings(provider: 'webspeech');
      const voices = [
        VoiceOption(id: 'en-1', name: 'Alex', language: 'en-US'),
        VoiceOption(id: 'zh-1', name: 'Ting', language: 'zh-CN'),
        VoiceOption(id: 'yue-1', name: 'Sinji', language: 'yue-HK'),
      ];
      expect(
        VoiceCatalog.optionsFor(system, false, systemVoices: voices)
            .map((v) => v.id),
        ['en-1'],
      );
      expect(
        VoiceCatalog.optionsFor(system, true, systemVoices: voices)
            .map((v) => v.id),
        ['zh-1', 'yue-1'],
      );

      const google = SpeechSettings(provider: 'google');
      expect(
        VoiceCatalog.optionsFor(google, false).map((v) => v.id),
        contains('en-US-Neural2-D'),
      );
    });

    test('voiceName resolves from options or falls back to id', () {
      const google = SpeechSettings(provider: 'google');
      expect(
        VoiceCatalog.voiceName(google, false, 'en-US-Neural2-D'),
        'Neural2-D (Male)',
      );
      expect(VoiceCatalog.voiceName(google, false, 'missing'), 'missing');
      expect(VoiceCatalog.voiceName(google, false, ''), '—');
    });

    test('chooseByHints keeps preferred, matches hints, then first voice', () {
      const voices = [
        VoiceOption(id: 'a', name: 'Voice One', language: 'en-US'),
        VoiceOption(id: 'b', name: 'Daniel Voice', language: 'en-US'),
        VoiceOption(id: 'c', name: 'Samantha Voice', language: 'en-US'),
      ];
      expect(
        VoiceCatalog.chooseByHints(voices, preferredId: 'a', hints: ['daniel'])
            ?.id,
        'a',
      );
      expect(
        VoiceCatalog.chooseByHints(voices, hints: ['daniel'])?.id,
        'b',
      );
      expect(
        VoiceCatalog.chooseByHints(voices,
                preferredId: 'a', hints: ['daniel'], avoidId: 'a')
            ?.id,
        'b',
      );
      expect(VoiceCatalog.chooseByHints(const [])?.id, isNull);
    });
  });
}
