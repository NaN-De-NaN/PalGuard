#include "manifest.hpp"

#include <algorithm>
#include <cctype>
#include <limits>
#include <map>
#include <string>
#include <utility>

#include "p0_root_open.hpp"

namespace palguard::p0 {

namespace {

enum class JsonKind { Null, Boolean, Number, String, Array, Object };

struct JsonValue final {
  JsonKind kind = JsonKind::Null;
  bool booleanValue = false;
  std::string scalar;
  std::vector<JsonValue> array;
  std::vector<std::pair<std::string, JsonValue>> object;
};

class JsonParser final {
 public:
  explicit JsonParser(const std::string_view input) : input_(input) {}

  [[nodiscard]] bool Parse(JsonValue& value) noexcept {
    try {
      if (!ParseValue(value, 0U)) {
        return false;
      }
      SkipWhitespace();
      return position_ == input_.size();
    } catch (...) {
      return false;
    }
  }

 private:
  void SkipWhitespace() noexcept {
    while (position_ < input_.size()) {
      const unsigned char character = static_cast<unsigned char>(input_[position_]);
      if (character != ' ' && character != '\t' && character != '\r' && character != '\n') {
        break;
      }
      ++position_;
    }
  }

  [[nodiscard]] bool ParseValue(JsonValue& value, const std::size_t depth) {
    if (depth > kMaximumJsonDepth || totalNodes_ >= kMaximumJsonNodes) {
      return false;
    }
    ++totalNodes_;
    SkipWhitespace();
    if (position_ >= input_.size()) {
      return false;
    }

    switch (input_[position_]) {
      case 'n':
        return ParseLiteral("null", JsonKind::Null, value);
      case 't':
        return ParseLiteral("true", JsonKind::Boolean, value, true);
      case 'f':
        return ParseLiteral("false", JsonKind::Boolean, value, false);
      case '"':
        value.kind = JsonKind::String;
        return ParseString(value.scalar);
      case '[':
        return ParseArray(value, depth);
      case '{':
        return ParseObject(value, depth);
      default:
        if (input_[position_] == '-' || std::isdigit(static_cast<unsigned char>(input_[position_])) != 0) {
          value.kind = JsonKind::Number;
          return ParseNumber(value.scalar);
        }
        return false;
    }
  }

  [[nodiscard]] bool ParseLiteral(const std::string_view literal,
                                  const JsonKind kind,
                                  JsonValue& value,
                                  const bool booleanValue = false) noexcept {
    if (input_.substr(position_, literal.size()) != literal) {
      return false;
    }
    position_ += literal.size();
    value.kind = kind;
    value.booleanValue = booleanValue;
    return true;
  }

  [[nodiscard]] bool AppendStringByte(std::string& value, const char character) {
    if (value.size() >= kMaximumJsonStringBytes || totalStringBytes_ >= kMaximumJsonTotalStringBytes) {
      return false;
    }
    value.push_back(character);
    ++totalStringBytes_;
    return true;
  }

  [[nodiscard]] bool ParseString(std::string& value) {
    if (position_ >= input_.size() || input_[position_] != '"') {
      return false;
    }
    ++position_;
    value.clear();
    while (position_ < input_.size()) {
      const unsigned char character = static_cast<unsigned char>(input_[position_++]);
      if (character == '"') {
        return IsValidUtf8(value);
      }
      if (character < 0x20U || character == 0U) {
        return false;
      }
      if (character != '\\') {
        if (!AppendStringByte(value, static_cast<char>(character))) {
          return false;
        }
        continue;
      }

      if (position_ >= input_.size()) {
        return false;
      }
      const char escaped = input_[position_++];
      switch (escaped) {
        case '"':
        case '\\':
        case '/':
          if (!AppendStringByte(value, escaped)) {
            return false;
          }
          break;
        case 'b':
          if (!AppendStringByte(value, '\b')) {
            return false;
          }
          break;
        case 'f':
          if (!AppendStringByte(value, '\f')) {
            return false;
          }
          break;
        case 'n':
          if (!AppendStringByte(value, '\n')) {
            return false;
          }
          break;
        case 'r':
          if (!AppendStringByte(value, '\r')) {
            return false;
          }
          break;
        case 't':
          if (!AppendStringByte(value, '\t')) {
            return false;
          }
          break;
        default:
          return false;
      }
    }
    return false;
  }

  [[nodiscard]] bool ParseNumber(std::string& value) {
    const std::size_t start = position_;
    if (input_[position_] == '-') {
      ++position_;
    }
    if (position_ >= input_.size()) {
      return false;
    }
    if (input_[position_] == '0') {
      ++position_;
      if (position_ < input_.size() && std::isdigit(static_cast<unsigned char>(input_[position_])) != 0) {
        return false;
      }
    } else {
      if (std::isdigit(static_cast<unsigned char>(input_[position_])) == 0) {
        return false;
      }
      while (position_ < input_.size() && std::isdigit(static_cast<unsigned char>(input_[position_])) != 0) {
        ++position_;
      }
    }

    if (position_ < input_.size() && input_[position_] == '.') {
      ++position_;
      const std::size_t fractionStart = position_;
      while (position_ < input_.size() && std::isdigit(static_cast<unsigned char>(input_[position_])) != 0) {
        ++position_;
      }
      if (fractionStart == position_) {
        return false;
      }
    }

    if (position_ < input_.size() && (input_[position_] == 'e' || input_[position_] == 'E')) {
      ++position_;
      if (position_ < input_.size() && (input_[position_] == '+' || input_[position_] == '-')) {
        ++position_;
      }
      const std::size_t exponentStart = position_;
      while (position_ < input_.size() && std::isdigit(static_cast<unsigned char>(input_[position_])) != 0) {
        ++position_;
      }
      if (exponentStart == position_) {
        return false;
      }
    }

    value.assign(input_.substr(start, position_ - start));
    return true;
  }

  [[nodiscard]] bool ParseArray(JsonValue& value, const std::size_t depth) {
    ++position_;
    value.kind = JsonKind::Array;
    value.array.clear();
    SkipWhitespace();
    if (position_ < input_.size() && input_[position_] == ']') {
      ++position_;
      return true;
    }

    while (position_ < input_.size()) {
      JsonValue item;
      if (value.array.size() >= kMaximumJsonArrayItems ||
          !ParseValue(item, depth + 1U)) {
        return false;
      }
      value.array.push_back(std::move(item));
      SkipWhitespace();
      if (position_ >= input_.size()) {
        return false;
      }
      if (input_[position_] == ']') {
        ++position_;
        return true;
      }
      if (input_[position_] != ',') {
        return false;
      }
      ++position_;
    }
    return false;
  }

  [[nodiscard]] bool ParseObject(JsonValue& value, const std::size_t depth) {
    ++position_;
    value.kind = JsonKind::Object;
    value.object.clear();
    SkipWhitespace();
    if (position_ < input_.size() && input_[position_] == '}') {
      ++position_;
      return true;
    }

    while (position_ < input_.size()) {
      if (value.object.size() >= kMaximumJsonObjectMembers) {
        return false;
      }
      std::string key;
      if (!ParseString(key)) {
        return false;
      }
      if (FindField(value, key) != nullptr) {
        return false;
      }
      SkipWhitespace();
      if (position_ >= input_.size() || input_[position_] != ':') {
        return false;
      }
      ++position_;
      JsonValue child;
      if (!ParseValue(child, depth + 1U)) {
        return false;
      }
      value.object.emplace_back(std::move(key), std::move(child));
      SkipWhitespace();
      if (position_ >= input_.size()) {
        return false;
      }
      if (input_[position_] == '}') {
        ++position_;
        return true;
      }
      if (input_[position_] != ',') {
        return false;
      }
      ++position_;
      SkipWhitespace();
    }
    return false;
  }

  [[nodiscard]] static const JsonValue* FindField(const JsonValue& object,
                                                   const std::string_view key) noexcept {
    for (const auto& [name, value] : object.object) {
      if (name == key) {
        return &value;
      }
    }
    return nullptr;
  }

  [[nodiscard]] static bool IsValidUtf8(const std::string_view value) noexcept {
    std::size_t index = 0;
    while (index < value.size()) {
      const unsigned char first = static_cast<unsigned char>(value[index++]);
      if (first <= 0x7FU) {
        continue;
      }

      std::size_t continuationCount = 0;
      std::uint32_t codePoint = 0;
      std::uint32_t minimum = 0;
      if (first >= 0xC2U && first <= 0xDFU) {
        continuationCount = 1;
        codePoint = first & 0x1FU;
        minimum = 0x80U;
      } else if (first >= 0xE0U && first <= 0xEFU) {
        continuationCount = 2;
        codePoint = first & 0x0FU;
        minimum = 0x800U;
      } else if (first >= 0xF0U && first <= 0xF4U) {
        continuationCount = 3;
        codePoint = first & 0x07U;
        minimum = 0x10000U;
      } else {
        return false;
      }
      if (index + continuationCount > value.size()) {
        return false;
      }
      for (std::size_t count = 0; count < continuationCount; ++count) {
        const unsigned char continuation = static_cast<unsigned char>(value[index++]);
        if ((continuation & 0xC0U) != 0x80U) {
          return false;
        }
        codePoint = (codePoint << 6U) | (continuation & 0x3FU);
      }
      if (codePoint < minimum || codePoint > 0x10FFFFU ||
          (codePoint >= 0xD800U && codePoint <= 0xDFFFU)) {
        return false;
      }
    }
    return true;
  }

  std::string_view input_;
  std::size_t position_ = 0;
  std::size_t totalNodes_ = 0;
  std::size_t totalStringBytes_ = 0;
};

[[nodiscard]] const JsonValue* Field(const JsonValue& object, const std::string_view name) noexcept {
  if (object.kind != JsonKind::Object) {
    return nullptr;
  }
  for (const auto& [key, value] : object.object) {
    if (key == name) {
      return &value;
    }
  }
  return nullptr;
}

[[nodiscard]] bool HasOnlyFields(const JsonValue& object,
                                 const std::initializer_list<std::string_view> allowed) noexcept {
  if (object.kind != JsonKind::Object) {
    return false;
  }
  for (const auto& [key, value] : object.object) {
    static_cast<void>(value);
    bool accepted = false;
    for (const std::string_view candidate : allowed) {
      if (key == candidate) {
        accepted = true;
        break;
      }
    }
    if (!accepted) {
      return false;
    }
  }
  return true;
}

[[nodiscard]] bool IsSafeText(const std::string_view value) noexcept {
  if (value.empty()) {
    return false;
  }
  for (const unsigned char character : value) {
    if (character == 0U || character < 0x20U) {
      return false;
    }
  }
  return true;
}

[[nodiscard]] bool GetString(const JsonValue& object,
                             const std::string_view fieldName,
                             std::string& output) noexcept {
  const JsonValue* value = Field(object, fieldName);
  if (value == nullptr || value->kind != JsonKind::String || !IsSafeText(value->scalar)) {
    return false;
  }
  output = value->scalar;
  return true;
}

[[nodiscard]] bool ParseUnsigned(const JsonValue& value, std::uint64_t& output) noexcept {
  if (value.kind != JsonKind::Number || value.scalar.empty()) {
    return false;
  }
  std::uint64_t parsed = 0;
  for (const unsigned char character : value.scalar) {
    if (character < '0' || character > '9') {
      return false;
    }
    const std::uint64_t digit = static_cast<std::uint64_t>(character - '0');
    if (parsed > (std::numeric_limits<std::uint64_t>::max() - digit) / 10ULL) {
      return false;
    }
    parsed = (parsed * 10ULL) + digit;
  }
  output = parsed;
  return true;
}

[[nodiscard]] int HexValue(const char character) noexcept {
  if (character >= '0' && character <= '9') {
    return character - '0';
  }
  if (character >= 'a' && character <= 'f') {
    return character - 'a' + 10;
  }
  return -1;
}

[[nodiscard]] bool ParseHexUint64(const std::string_view value, std::uint64_t& output) noexcept {
  if (value.size() != 16U) {
    return false;
  }
  std::uint64_t parsed = 0;
  for (const char character : value) {
    const int digit = HexValue(character);
    if (digit < 0) {
      return false;
    }
    parsed = (parsed << 4U) | static_cast<std::uint64_t>(digit);
  }
  output = parsed;
  return true;
}

[[nodiscard]] bool IsAllowedEvidenceId(const std::string_view value) noexcept {
  return value == "WIN-ROOT-01" || value == "WIN-OPEN-01" || value == "WIN-ID-01";
}

[[nodiscard]] bool ParseHexBytes(const std::string_view value,
                                 std::uint8_t* output,
                                 const std::size_t outputSize) noexcept {
  if (value.size() != outputSize * 2U) {
    return false;
  }
  for (std::size_t index = 0; index < outputSize; ++index) {
    const int high = HexValue(value[index * 2U]);
    const int low = HexValue(value[index * 2U + 1U]);
    if (high < 0 || low < 0) {
      return false;
    }
    output[index] = static_cast<std::uint8_t>((high << 4) | low);
  }
  return true;
}

[[nodiscard]] bool ParseExpectedIdentity(const JsonValue* value, FileIdentity& output) noexcept {
  if (value == nullptr || !HasOnlyFields(*value, {"volumeSerialNumber", "fileId128"})) {
    return false;
  }
  std::string volumeSerial;
  std::string fileId;
  if (!GetString(*value, "volumeSerialNumber", volumeSerial) ||
      !GetString(*value, "fileId128", fileId) ||
      !ParseHexUint64(volumeSerial, output.volumeSerialNumber) ||
      !ParseHexBytes(fileId, output.fileId128.data(), output.fileId128.size())) {
    return false;
  }
  return output.volumeSerialNumber != 0ULL &&
         !std::all_of(output.fileId128.begin(), output.fileId128.end(),
                      [](const std::uint8_t byte) { return byte == 0U; });
}

[[nodiscard]] bool ParseState(const std::string_view value, SupportState& output) noexcept {
  if (value == "SUPPORTED") {
    output = SupportState::Supported;
  } else if (value == "REJECTED") {
    output = SupportState::Rejected;
  } else if (value == "UNSUPPORTED") {
    output = SupportState::Unsupported;
  } else if (value == "UNVERIFIED") {
    output = SupportState::Unverified;
  } else if (value == "FAILED") {
    output = SupportState::Failed;
  } else {
    return false;
  }
  return true;
}

[[nodiscard]] std::string ExpectedRootPath(const std::string_view runId) {
  return "C:\\PalGuard-Lab\\stage2-cne-p0\\runs\\" + std::string(runId) + "\\root";
}

[[nodiscard]] std::string ExpectedEvidencePath(const std::string_view runId) {
  return "C:\\PalGuard-Lab\\stage2-cne-p0\\runs\\" + std::string(runId) + "\\evidence";
}

[[nodiscard]] std::wstring ExpectedManifestPath(const std::string_view runId) {
  return std::wstring(kLabParentPath) + L"\\control\\" + ToWideAscii(runId) + L"\\run-manifest.json";
}

void CloseManifestHandle(WinHandle& handle, OperationError& error) noexcept {
  if (handle.valid() && !handle.Close()) {
    error.supportState = SupportState::Failed;
    error.cleanupWin32Error = handle.close_result().rawWin32Error;
    error.hasCleanupWin32Error = true;
  }
}

}  // namespace

bool IsValidRunId(const std::string_view runId) noexcept {
  if (runId.size() != 32U) {
    return false;
  }
  for (const char character : runId) {
    if (!((character >= '0' && character <= '9') || (character >= 'a' && character <= 'f'))) {
      return false;
    }
  }
  return true;
}

bool ParseRunIdArgument(const std::wstring_view argument, std::string& runId) noexcept {
  constexpr std::wstring_view prefix = L"--run-id=";
  if (argument.size() <= prefix.size() || argument.substr(0, prefix.size()) != prefix) {
    return false;
  }
  const std::wstring_view wideRunId = argument.substr(prefix.size());
  if (wideRunId.size() != 32U) {
    return false;
  }
  runId.clear();
  runId.reserve(wideRunId.size());
  for (const wchar_t character : wideRunId) {
    if (character > 0x7FU) {
      return false;
    }
    runId.push_back(static_cast<char>(character));
  }
  return IsValidRunId(runId);
}

bool IsValidChildComponent(const std::string_view childComponent) noexcept {
  if (childComponent.empty() || childComponent.size() > kMaximumChildComponentBytes ||
      childComponent == "." || childComponent == ".." || childComponent.front() == ' ' ||
      childComponent.back() == ' ' || childComponent.back() == '.') {
    return false;
  }
  for (const unsigned char character : childComponent) {
    if (character > 0x7FU || character == 0U || character < 0x20U || character == ':' ||
        character == '\\' || character == '/' || character == '"' || character == '*' ||
        character == '?' || character == '<' || character == '>' || character == '|') {
      return false;
    }
  }

  std::string deviceName;
  for (const char character : childComponent) {
    if (character == '.') {
      break;
    }
    deviceName.push_back(static_cast<char>(std::toupper(static_cast<unsigned char>(character))));
  }
  if (deviceName == "CON" || deviceName == "PRN" || deviceName == "AUX" || deviceName == "NUL") {
    return false;
  }
  if (deviceName.size() == 4U &&
      (deviceName.starts_with("COM") || deviceName.starts_with("LPT")) &&
      deviceName.back() >= '1' && deviceName.back() <= '9') {
    return false;
  }
  return true;
}

std::wstring ToWideAscii(const std::string_view value) noexcept {
  std::wstring output;
  output.reserve(value.size());
  for (const unsigned char character : value) {
    if (character > 0x7FU) {
      return {};
    }
    output.push_back(static_cast<wchar_t>(character));
  }
  return output;
}

ManifestReadResult ParseAndValidateManifest(const std::string_view payload,
                                            const std::string_view expectedRunId) noexcept {
  ManifestReadResult result;
  if (!IsValidRunId(expectedRunId) || payload.empty() || payload.size() > kManifestMaximumBytes) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }

  JsonValue root;
  JsonParser parser(payload);
  if (!parser.Parse(root) || !HasOnlyFields(root, {"schemaVersion", "runId", "createdAt", "controllerBuildId",
                                                   "environmentTupleId", "labBoundaryId", "labRoot", "labRootRef",
                                                   "labRootRelativeComponents", "expectedRootType", "expectedRootIdentity",
                                                   "expectedEvidenceSinkIdentity", "cases", "artifactSinkRef",
                                                   "ownership", "limits"})) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }

  Manifest manifest;
  if (!GetString(root, "schemaVersion", manifest.schemaVersion) || manifest.schemaVersion != kManifestSchema ||
      !GetString(root, "runId", manifest.runId) || manifest.runId != expectedRunId ||
      !GetString(root, "createdAt", manifest.createdAt) || !GetString(root, "controllerBuildId", manifest.controllerBuildId) ||
      !GetString(root, "environmentTupleId", manifest.environmentTupleId) ||
      !GetString(root, "labBoundaryId", manifest.labBoundaryId) || manifest.labBoundaryId != kBoundaryId ||
      !GetString(root, "labRoot", manifest.labRoot) || !GetString(root, "labRootRef", manifest.labRootRef) ||
      !GetString(root, "expectedRootType", manifest.expectedRootType) || manifest.expectedRootType != kExpectedRootType ||
      !GetString(root, "artifactSinkRef", manifest.artifactSinkRef)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }

  const std::string expectedRoot = ExpectedRootPath(expectedRunId);
  const std::string expectedEvidence = ExpectedEvidencePath(expectedRunId);
  if (manifest.labRoot != expectedRoot || manifest.labRootRef != ("runs\\" + std::string(expectedRunId) + "\\root") ||
      manifest.artifactSinkRef != expectedEvidence) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }

  const JsonValue* rootComponents = Field(root, "labRootRelativeComponents");
  if (rootComponents == nullptr || rootComponents->kind != JsonKind::Array || rootComponents->array.size() != 3U) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }
  const std::array<std::string_view, 3> expectedComponents{"runs", expectedRunId, "root"};
  for (std::size_t index = 0; index < expectedComponents.size(); ++index) {
    if (rootComponents->array[index].kind != JsonKind::String ||
        rootComponents->array[index].scalar != expectedComponents[index]) {
      result.error = MakeInputError(ErrorFamily::BoundaryRejected);
      return result;
    }
    manifest.labRootRelativeComponents.push_back(rootComponents->array[index].scalar);
  }

  if (!ParseExpectedIdentity(Field(root, "expectedRootIdentity"), manifest.expectedRootIdentity) ||
      !ParseExpectedIdentity(Field(root, "expectedEvidenceSinkIdentity"), manifest.expectedEvidenceSinkIdentity)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }

  const JsonValue* cases = Field(root, "cases");
  if (cases == nullptr || cases->kind != JsonKind::Array ||
      cases->array.size() != kMaximumCases) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  for (const JsonValue& caseValue : cases->array) {
    if (!HasOnlyFields(caseValue, {"caseId", "evidenceIds", "phase", "childComponent", "expectedObjectKind",
                                   "requestedOperationProfileId", "expectedSupportDisposition"})) {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    ManifestCase manifestCase;
    std::string disposition;
    if (!GetString(caseValue, "caseId", manifestCase.caseId) ||
        !GetString(caseValue, "phase", manifestCase.phase) ||
        !GetString(caseValue, "childComponent", manifestCase.childComponent) ||
        !GetString(caseValue, "expectedObjectKind", manifestCase.expectedObjectKind) ||
        !GetString(caseValue, "requestedOperationProfileId", manifestCase.requestedOperationProfileId) ||
        !GetString(caseValue, "expectedSupportDisposition", disposition) ||
        !IsValidChildComponent(manifestCase.childComponent) ||
        manifestCase.phase != "P0" ||
        (manifestCase.expectedObjectKind != "file" && manifestCase.expectedObjectKind != "directory") ||
        manifestCase.requestedOperationProfileId != "P0_CHILD_OPEN_V1" ||
        !ParseState(disposition, manifestCase.expectedSupportDisposition)) {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    const JsonValue* evidenceIds = Field(caseValue, "evidenceIds");
    if (evidenceIds == nullptr || evidenceIds->kind != JsonKind::Array || evidenceIds->array.empty() ||
        evidenceIds->array.size() > 3U) {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    for (const JsonValue& evidenceId : evidenceIds->array) {
      if (evidenceId.kind != JsonKind::String || !IsAllowedEvidenceId(evidenceId.scalar) ||
          std::find(manifestCase.evidenceIds.begin(), manifestCase.evidenceIds.end(), evidenceId.scalar) != manifestCase.evidenceIds.end()) {
        result.error = MakeInputError(ErrorFamily::InputInvalid);
        return result;
      }
      manifestCase.evidenceIds.push_back(evidenceId.scalar);
    }
    for (const ManifestCase& existing : manifest.cases) {
      if (existing.caseId == manifestCase.caseId) {
        result.error = MakeInputError(ErrorFamily::InputInvalid);
        return result;
      }
    }
    manifest.cases.push_back(std::move(manifestCase));
  }

  const JsonValue* ownership = Field(root, "ownership");
  if (ownership == nullptr || !HasOnlyFields(*ownership, {"controller", "observer", "destructiveOperations"}) ||
      !GetString(*ownership, "controller", manifest.ownership.controller) ||
      !GetString(*ownership, "observer", manifest.ownership.observer)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  const JsonValue* destructiveOperations = Field(*ownership, "destructiveOperations");
  if (destructiveOperations == nullptr || destructiveOperations->kind != JsonKind::Boolean ||
      destructiveOperations->booleanValue) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }
  manifest.ownership.destructiveOperations = false;

  const JsonValue* limits = Field(root, "limits");
  if (limits == nullptr ||
      !HasOnlyFields(*limits, {"maxManifestBytes", "maxArtifactBytes", "maxRunBytes", "maxCases",
                               "maxChildComponentBytes"})) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  const JsonValue* maxManifestBytes = Field(*limits, "maxManifestBytes");
  const JsonValue* maxArtifactBytes = Field(*limits, "maxArtifactBytes");
  const JsonValue* maxRunBytes = Field(*limits, "maxRunBytes");
  const JsonValue* maxCases = Field(*limits, "maxCases");
  const JsonValue* maxChildComponentBytes = Field(*limits, "maxChildComponentBytes");
  if (maxManifestBytes == nullptr || maxArtifactBytes == nullptr || maxRunBytes == nullptr ||
      maxCases == nullptr || maxChildComponentBytes == nullptr ||
      !ParseUnsigned(*maxManifestBytes, manifest.limits.maxManifestBytes) ||
      !ParseUnsigned(*maxArtifactBytes, manifest.limits.maxArtifactBytes) ||
      !ParseUnsigned(*maxRunBytes, manifest.limits.maxRunBytes) ||
      !ParseUnsigned(*maxCases, manifest.limits.maxCases) ||
      !ParseUnsigned(*maxChildComponentBytes, manifest.limits.maxChildComponentBytes) ||
      manifest.limits.maxManifestBytes != kManifestMaximumBytes ||
      manifest.limits.maxArtifactBytes != kArtifactMaximumBytes ||
      manifest.limits.maxRunBytes != kRunMaximumBytes || manifest.limits.maxCases != kMaximumCases ||
      manifest.limits.maxChildComponentBytes != kMaximumChildComponentBytes) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    return result;
  }

  manifest.manifestPath = ExpectedManifestPath(expectedRunId);
  manifest.labRootPath = ToWideAscii(manifest.labRoot);
  manifest.validatedPayload.assign(payload);
  manifest.evidencePath = ToWideAscii(manifest.artifactSinkRef);
  if (manifest.labRootPath.empty() || manifest.evidencePath.empty()) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }

  result.success = true;
  result.manifest = std::move(manifest);
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

ManifestReadResult ReadAndValidateManifest(const std::string_view runId) noexcept {
  ManifestReadResult result;
  if (!IsValidRunId(runId)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }

  const std::wstring manifestPath = ExpectedManifestPath(runId);
  const HANDLE rawHandle = CreateFileW(manifestPath.c_str(),
                                       profile::kManifestReadDesiredAccess,
                                       profile::kManifestReadShareMode,
                                       nullptr,
                                       profile::kManifestReadCreationDisposition,
                                       profile::kManifestReadFlags,
                                       nullptr);
  if (rawHandle == INVALID_HANDLE_VALUE) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    return result;
  }

  WinHandle manifestHandle(rawHandle);
  const TagObservation tag = QueryTagInfo(manifestHandle.get());
  if (!tag.success) {
    result.error = tag.error;
    CloseManifestHandle(manifestHandle, result.error);
    return result;
  }
  if ((tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0U ||
      (tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0U || tag.reparseTag != 0U) {
    result.error = MakeInputError(ErrorFamily::ObjectTypeRejected);
    CloseManifestHandle(manifestHandle, result.error);
    return result;
  }

  LARGE_INTEGER fileSize{};
  if (!GetFileSizeEx(manifestHandle.get(), &fileSize)) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    CloseManifestHandle(manifestHandle, result.error);
    return result;
  }
  if (fileSize.QuadPart <= 0 || static_cast<std::uint64_t>(fileSize.QuadPart) > kManifestMaximumBytes ||
      fileSize.QuadPart > static_cast<LONGLONG>(std::numeric_limits<DWORD>::max())) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    CloseManifestHandle(manifestHandle, result.error);
    return result;
  }

  std::string payload(static_cast<std::size_t>(fileSize.QuadPart), '\0');
  DWORD bytesRead = 0;
  if (!ReadFile(manifestHandle.get(), payload.data(), static_cast<DWORD>(payload.size()), &bytesRead, nullptr)) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    CloseManifestHandle(manifestHandle, result.error);
    return result;
  }
  if (bytesRead != payload.size()) {
    result.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
    CloseManifestHandle(manifestHandle, result.error);
    return result;
  }
  ManifestReadResult parsed = ParseAndValidateManifest(payload, runId);
  if (!manifestHandle.Close()) {
    parsed.manifestClose = manifestHandle.close_result();
    if (parsed.success) {
      parsed.error.supportState = SupportState::Failed;
      parsed.error.family = ErrorFamily::CleanupFailed;
      parsed.error.cleanupWin32Error = manifestHandle.close_result().rawWin32Error;
      parsed.error.hasCleanupWin32Error = true;
    }
    return parsed;
  }
  parsed.manifestClose = manifestHandle.close_result();
  return parsed;
}

namespace {

bool ParseP1State(const std::string_view value, SupportState& output) noexcept {
  if (value == "SUPPORTED") output = SupportState::Supported;
  else if (value == "SUPPORTED_LOCAL_BASELINE") output = SupportState::SupportedLocalBaseline;
  else if (value == "BLOCKED_PRIVILEGE") output = SupportState::BlockedPrivilege;
  else if (value == "BLOCKED_SETUP") output = SupportState::BlockedSetup;
  else if (value == "UNSUPPORTED") output = SupportState::Unsupported;
  else if (value == "UNVERIFIED") output = SupportState::Unverified;
  else if (value == "FAILED") output = SupportState::Failed;
  else return false;
  return true;
}

bool ParseNullableIdentity(const JsonValue* value, bool& present, FileIdentity& identity) noexcept {
  if (value == nullptr) return false;
  if (value->kind == JsonKind::Null) {
    present = false;
    return true;
  }
  present = ParseExpectedIdentity(value, identity);
  return present;
}

std::string ExpectedP1RootPath(const std::string_view runId) {
  return "C:\\PalGuard-Lab\\stage2-cne-p1\\runs\\" + std::string(runId) + "\\root";
}
std::string ExpectedP1EvidencePath(const std::string_view runId) {
  return "C:\\PalGuard-Lab\\stage2-cne-p1\\runs\\" + std::string(runId) + "\\evidence";
}
std::wstring ExpectedP1ManifestPath(const std::string_view runId) {
  return std::wstring(kP1LabParentPath) + L"\\control\\" + ToWideAscii(runId) + L"\\run-manifest.json";
}std::string ExpectedP2RootPath(const std::string_view runId) {
  return "C:\\PalGuard-Lab\\stage2-cne-p2\\runs\\" + std::string(runId) + "\\root";
}
std::string ExpectedP2EvidencePath(const std::string_view runId) {
  return "C:\\PalGuard-Lab\\stage2-cne-p2\\runs\\" + std::string(runId) + "\\evidence";
}
std::wstring ExpectedP2ManifestPath(const std::string_view runId) {
  return std::wstring(kP2LabParentPath) + L"\\control\\" + ToWideAscii(runId) + L"\\run-manifest.json";
}
[[nodiscard]] bool IsP2CaseId(const std::string_view value) noexcept {
  return value == "LAB-NORMAL-03" || value == "LAB-NORMAL-04" || value == "LAB-ENUM-01" ||
         value == "LAB-ENUM-02" || value == "LAB-ENUM-03" || value == "LAB-ENUM-04" ||
         value == "LAB-ENUM-REOPEN-01";
}
[[nodiscard]] std::string P2DirectoryForCase(const std::string_view caseId) {
  return caseId == "LAB-NORMAL-03" ? "mixed" : caseId == "LAB-NORMAL-04" ? "empty" : "corpus";
}

bool ValidateP1CaseContract(const P1ManifestCase& item) noexcept {
  constexpr std::uint32_t symlinkTag = 0xA000000CU;
  constexpr std::uint32_t mountPointTag = 0xA0000003U;
  const bool blocked = item.expectedSupportDisposition == SupportState::BlockedPrivilege ||
                       item.expectedSupportDisposition == SupportState::BlockedSetup;
  auto identities = [&]() { return blocked ? (!item.hasExpectedNodeIdentity && item.hasExpectedTargetIdentity) :
                                    (item.expectedSupportDisposition == SupportState::Supported &&
                                     item.hasExpectedNodeIdentity && item.hasExpectedTargetIdentity); };
  if (item.caseId == "LAB-P1-CONTROL-01") {
    return item.evidenceIds == std::vector<std::string>{"WIN-REPARSE-01"} &&
           item.components == std::vector<std::string>{"ordinary-file.bin", "ordinary-dir"} &&
           item.expectedObjectKind == "control" && item.expectedReparseKind == "ordinary" &&
           item.expectedReparseTag == 0U && !item.hasExpectedNodeIdentity &&
           !item.hasExpectedTargetIdentity && item.requestedOperationProfileId == "P1_CONTROL_V1" &&
           item.expectedSupportDisposition == SupportState::Supported;
  }
  if (item.caseId == "LAB-REPARSE-01") {
    return item.components == std::vector<std::string>{"file-link"} && item.expectedObjectKind == "file" &&
           item.expectedReparseKind == "file-symlink" && item.expectedReparseTag == symlinkTag && identities() &&
           item.requestedOperationProfileId == "P1_REPARSE_NODE_V1";
  }
  if (item.caseId == "LAB-REPARSE-02") {
    return item.components == std::vector<std::string>{"directory-link"} && item.expectedObjectKind == "directory" &&
           item.expectedReparseKind == "directory-symlink" && item.expectedReparseTag == symlinkTag && identities() &&
           item.requestedOperationProfileId == "P1_REPARSE_NODE_V1";
  }
  if (item.caseId == "LAB-REPARSE-03") {
    return item.components == std::vector<std::string>{"junction-link"} && item.expectedObjectKind == "directory" &&
           item.expectedReparseKind == "junction" && item.expectedReparseTag == mountPointTag && identities() &&
           item.requestedOperationProfileId == "P1_REPARSE_NODE_V1";
  }
  if (item.caseId == "LAB-REPARSE-06") {
    return item.components == std::vector<std::string>{"ancestor-link", "target-sentinel.bin"} &&
           item.expectedObjectKind == "directory" && item.expectedReparseKind == "ancestor-reparse" &&
           item.expectedReparseTag == symlinkTag && identities() &&
           item.requestedOperationProfileId == "P1_REPARSE_ANCESTOR_V1";
  }
  if (item.caseId == "LAB-REPARSE-07") {
    return item.components == std::vector<std::string>{"normal-parent", "final-link"} &&
           item.expectedObjectKind == "directory" && item.expectedReparseKind == "final-reparse" &&
           item.expectedReparseTag == symlinkTag && identities() &&
           item.requestedOperationProfileId == "P1_REPARSE_FINAL_V1";
  }
  if (item.caseId == "LAB-P1-VOLUME-01") {
    return item.evidenceIds == std::vector<std::string>{"WIN-VOLUME-01"} && item.components.empty() &&
           item.expectedObjectKind == "volume" && item.expectedReparseKind == "local-volume" &&
           item.expectedReparseTag == 0U && !item.hasExpectedNodeIdentity && !item.hasExpectedTargetIdentity &&
           item.requestedOperationProfileId == "P1_LOCAL_VOLUME_V1" &&
           item.expectedSupportDisposition == SupportState::SupportedLocalBaseline;
  }
  return false;
}

}  // namespace

P1ManifestReadResult ParseAndValidateP1Manifest(const std::string_view payload,
                                                const std::string_view expectedRunId) noexcept {
  P1ManifestReadResult result;
  if (!IsValidRunId(expectedRunId) || payload.empty() || payload.size() > kManifestMaximumBytes) {
    result.error = MakeInputError(ErrorFamily::InputInvalid); return result;
  }
  JsonValue root; JsonParser parser(payload);
  if (!parser.Parse(root) || !HasOnlyFields(root, {"schemaVersion","runId","createdAt","controllerBuildId",
      "environmentTupleId","labBoundaryId","labRoot","labRootRef","labRootRelativeComponents",
      "expectedRootType","expectedRootIdentity","expectedEvidenceSinkIdentity","cases","artifactSinkRef",
      "ownership","limits"})) {
    result.error = MakeInputError(ErrorFamily::InputInvalid); return result;
  }
  P1Manifest manifest;
  if (!GetString(root,"schemaVersion",manifest.schemaVersion) || manifest.schemaVersion != kP1ManifestSchema ||
      !GetString(root,"runId",manifest.runId) || manifest.runId != expectedRunId ||
      !GetString(root,"createdAt",manifest.createdAt) || !GetString(root,"controllerBuildId",manifest.controllerBuildId) ||
      !GetString(root,"environmentTupleId",manifest.environmentTupleId) ||
      !GetString(root,"labBoundaryId",manifest.labBoundaryId) || manifest.labBoundaryId != kP1BoundaryId ||
      !GetString(root,"labRoot",manifest.labRoot) || !GetString(root,"labRootRef",manifest.labRootRef) ||
      !GetString(root,"expectedRootType",manifest.expectedRootType) || manifest.expectedRootType != "directory" ||
      !GetString(root,"artifactSinkRef",manifest.artifactSinkRef)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid); return result;
  }
  const std::string expectedRoot = ExpectedP1RootPath(expectedRunId);
  const std::string expectedEvidence = ExpectedP1EvidencePath(expectedRunId);
  if (manifest.labRoot != expectedRoot || manifest.labRootRef != "runs\\" + std::string(expectedRunId) + "\\root" ||
      manifest.artifactSinkRef != expectedEvidence) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected); return result;
  }
  const JsonValue* rootComponents = Field(root,"labRootRelativeComponents");
  if (rootComponents == nullptr || rootComponents->kind != JsonKind::Array || rootComponents->array.size() != 3U) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected); return result;
  }
  const std::array<std::string_view,3> expectedComponents{"runs",expectedRunId,"root"};
  for (std::size_t i=0;i<3U;++i) {
    if (rootComponents->array[i].kind != JsonKind::String || rootComponents->array[i].scalar != expectedComponents[i]) {
      result.error = MakeInputError(ErrorFamily::BoundaryRejected); return result;
    }
    manifest.labRootRelativeComponents.push_back(rootComponents->array[i].scalar);
  }
  if (!ParseExpectedIdentity(Field(root,"expectedRootIdentity"),manifest.expectedRootIdentity) ||
      !ParseExpectedIdentity(Field(root,"expectedEvidenceSinkIdentity"),manifest.expectedEvidenceSinkIdentity)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid); return result;
  }
  const JsonValue* cases=Field(root,"cases");
  if (cases==nullptr || cases->kind!=JsonKind::Array || cases->array.size()!=kP1MaximumCases) {
    result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
  }
  for (const JsonValue& value : cases->array) {
    if (!HasOnlyFields(value,{"caseId","evidenceIds","phase","components","expectedObjectKind",
        "expectedReparseKind","expectedReparseTag","expectedNodeIdentity","expectedTargetIdentity",
        "requestedOperationProfileId","expectedSupportDisposition"})) {
      result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
    }
    P1ManifestCase item; std::string disposition; std::uint64_t tag=0;
    const JsonValue* tagValue=Field(value,"expectedReparseTag");
    if (!GetString(value,"caseId",item.caseId) || !GetString(value,"phase",item.phase) || item.phase!="P1" ||
        !GetString(value,"expectedObjectKind",item.expectedObjectKind) ||
        !GetString(value,"expectedReparseKind",item.expectedReparseKind) ||
        !GetString(value,"requestedOperationProfileId",item.requestedOperationProfileId) ||
        !GetString(value,"expectedSupportDisposition",disposition) || !ParseP1State(disposition,item.expectedSupportDisposition) ||
        tagValue==nullptr || !ParseUnsigned(*tagValue,tag) || tag>std::numeric_limits<std::uint32_t>::max() ||
        !ParseNullableIdentity(Field(value,"expectedNodeIdentity"),item.hasExpectedNodeIdentity,item.expectedNodeIdentity) ||
        !ParseNullableIdentity(Field(value,"expectedTargetIdentity"),item.hasExpectedTargetIdentity,item.expectedTargetIdentity)) {
      result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
    }
    item.expectedReparseTag=static_cast<std::uint32_t>(tag);
    const JsonValue* components=Field(value,"components");
    if (components==nullptr || components->kind!=JsonKind::Array || components->array.size()>kP1MaximumComponents) {
      result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
    }
    for (const JsonValue& component:components->array) {
      if (component.kind!=JsonKind::String || !IsValidChildComponent(component.scalar)) {
        result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
      }
      item.components.push_back(component.scalar);
    }
    const JsonValue* evidenceIds=Field(value,"evidenceIds");
    if (evidenceIds==nullptr || evidenceIds->kind!=JsonKind::Array || evidenceIds->array.empty() || evidenceIds->array.size()>2U) {
      result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
    }
    for (const JsonValue& evidence:evidenceIds->array) {
      if (evidence.kind!=JsonKind::String || (evidence.scalar!="WIN-REPARSE-01" && evidence.scalar!="WIN-VOLUME-01") ||
          std::find(item.evidenceIds.begin(),item.evidenceIds.end(),evidence.scalar)!=item.evidenceIds.end()) {
        result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
      }
      item.evidenceIds.push_back(evidence.scalar);
    }
    if (!ValidateP1CaseContract(item) || std::any_of(manifest.cases.begin(),manifest.cases.end(),
        [&](const P1ManifestCase& old){return old.caseId==item.caseId;})) {
      result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
    }
    manifest.cases.push_back(std::move(item));
  }
  const JsonValue* ownership=Field(root,"ownership");
  const JsonValue* destructive=ownership==nullptr?nullptr:Field(*ownership,"destructiveOperations");
  if (ownership==nullptr || !HasOnlyFields(*ownership,{"controller","observer","destructiveOperations"}) ||
      !GetString(*ownership,"controller",manifest.ownership.controller) || !GetString(*ownership,"observer",manifest.ownership.observer) ||
      destructive==nullptr || destructive->kind!=JsonKind::Boolean || destructive->booleanValue) {
    result.error=MakeInputError(ErrorFamily::BoundaryRejected); return result;
  }
  manifest.ownership.destructiveOperations=false;
  const JsonValue* limits=Field(root,"limits");
  if (limits==nullptr || !HasOnlyFields(*limits,{"maxManifestBytes","maxArtifactBytes","maxRunBytes","maxCases",
      "maxChildComponentBytes","maxComponents","maxReparseBytes"})) {
    result.error=MakeInputError(ErrorFamily::InputInvalid); return result;
  }
  auto readLimit=[&](const char* name,std::uint64_t& out){const JsonValue* v=Field(*limits,name);return v!=nullptr&&ParseUnsigned(*v,out);};
  if (!readLimit("maxManifestBytes",manifest.limits.maxManifestBytes) ||
      !readLimit("maxArtifactBytes",manifest.limits.maxArtifactBytes) || !readLimit("maxRunBytes",manifest.limits.maxRunBytes) ||
      !readLimit("maxCases",manifest.limits.maxCases) || !readLimit("maxChildComponentBytes",manifest.limits.maxChildComponentBytes) ||
      !readLimit("maxComponents",manifest.maxComponents) || !readLimit("maxReparseBytes",manifest.maxReparseBytes) ||
      manifest.limits.maxManifestBytes!=kManifestMaximumBytes || manifest.limits.maxArtifactBytes!=kArtifactMaximumBytes ||
      manifest.limits.maxRunBytes!=kRunMaximumBytes || manifest.limits.maxCases!=kP1MaximumCases ||
      manifest.limits.maxChildComponentBytes!=kMaximumChildComponentBytes || manifest.maxComponents!=kP1MaximumComponents ||
      manifest.maxReparseBytes!=kP1MaximumReparseBytes) {
    result.error=MakeInputError(ErrorFamily::ObservationLimitExceeded); return result;
  }
  manifest.manifestPath=ExpectedP1ManifestPath(expectedRunId); manifest.labRootPath=ToWideAscii(manifest.labRoot);
  manifest.evidencePath=ToWideAscii(manifest.artifactSinkRef); manifest.validatedPayload.assign(payload);
  if (manifest.labRootPath.empty()||manifest.evidencePath.empty()) {result.error=MakeInputError(ErrorFamily::BoundaryRejected);return result;}
  result.success=true; result.manifest=std::move(manifest); result.error.supportState=SupportState::Supported;
  result.error.family=ErrorFamily::HostStateUnknown; return result;
}

P1ManifestReadResult ReadAndValidateP1Manifest(const std::string_view runId) noexcept {
  P1ManifestReadResult result;
  if (!IsValidRunId(runId)) {result.error=MakeInputError(ErrorFamily::InputInvalid);return result;}
  const std::wstring path=ExpectedP1ManifestPath(runId);
  const HANDLE raw=CreateFileW(path.c_str(),profile::kManifestReadDesiredAccess,profile::kManifestReadShareMode,nullptr,
      profile::kManifestReadCreationDisposition,profile::kManifestReadFlags,nullptr);
  if (raw==INVALID_HANDLE_VALUE) {result.error=MakeWin32Error(GetLastError());return result;}
  WinHandle handle(raw); const TagObservation tag=QueryTagInfo(handle.get());
  if (!tag.success || (tag.fileAttributes&FILE_ATTRIBUTE_DIRECTORY)!=0U ||
      (tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U || tag.reparseTag!=0U) {
    result.error=tag.success?MakeInputError(ErrorFamily::ObjectTypeRejected):tag.error; CloseManifestHandle(handle,result.error);
    result.manifestClose=handle.close_result(); return result;
  }
  LARGE_INTEGER size{};
  if (!GetFileSizeEx(handle.get(),&size) || size.QuadPart<=0 || static_cast<std::uint64_t>(size.QuadPart)>kManifestMaximumBytes ||
      size.QuadPart>static_cast<LONGLONG>(std::numeric_limits<DWORD>::max())) {
    result.error=MakeInputError(ErrorFamily::ObservationLimitExceeded); CloseManifestHandle(handle,result.error);
    result.manifestClose=handle.close_result(); return result;
  }
  std::string payload(static_cast<std::size_t>(size.QuadPart),'\0'); DWORD read=0;
  if (!ReadFile(handle.get(),payload.data(),static_cast<DWORD>(payload.size()),&read,nullptr)) {
    result.error=MakeWin32Error(GetLastError()); CloseManifestHandle(handle,result.error); result.manifestClose=handle.close_result(); return result;
  }
  if (read!=payload.size()) {
    result.error=MakeInputError(ErrorFamily::ArtifactIncomplete); CloseManifestHandle(handle,result.error); result.manifestClose=handle.close_result(); return result;
  }
  P1ManifestReadResult parsed=ParseAndValidateP1Manifest(payload,runId); CloseManifestHandle(handle,parsed.error);
  parsed.manifestClose=handle.close_result(); if (!parsed.manifestClose.succeeded) parsed.success=false; return parsed;
}

P2ManifestReadResult ParseAndValidateP2Manifest(const std::string_view payload,
                                                const std::string_view expectedRunId) noexcept {
  P2ManifestReadResult result;
  if (!IsValidRunId(expectedRunId) || payload.empty() || payload.size() > kManifestMaximumBytes) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  JsonValue root;
  JsonParser parser(payload);
  if (!parser.Parse(root) || !HasOnlyFields(root, {"schemaVersion", "runId", "createdAt", "controllerBuildId",
      "environmentTupleId", "labBoundaryId", "labRoot", "labRootRef", "labRootRelativeComponents",
      "expectedRootType", "expectedRootIdentity", "expectedEvidenceSinkIdentity", "cases", "artifactSinkRef",
      "ownership", "limits"})) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  P2Manifest manifest;
  if (!GetString(root, "schemaVersion", manifest.schemaVersion) || manifest.schemaVersion != kP2ManifestSchema ||
      !GetString(root, "runId", manifest.runId) || manifest.runId != expectedRunId ||
      !GetString(root, "createdAt", manifest.createdAt) || !GetString(root, "controllerBuildId", manifest.controllerBuildId) ||
      !GetString(root, "environmentTupleId", manifest.environmentTupleId) ||
      !GetString(root, "labBoundaryId", manifest.labBoundaryId) || manifest.labBoundaryId != kP2BoundaryId ||
      !GetString(root, "labRoot", manifest.labRoot) || !GetString(root, "labRootRef", manifest.labRootRef) ||
      !GetString(root, "expectedRootType", manifest.expectedRootType) || manifest.expectedRootType != "directory" ||
      !GetString(root, "artifactSinkRef", manifest.artifactSinkRef)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  const std::string expectedRoot = ExpectedP2RootPath(expectedRunId);
  const std::string expectedEvidence = ExpectedP2EvidencePath(expectedRunId);
  if (manifest.labRoot != expectedRoot || manifest.labRootRef != "runs\\" + std::string(expectedRunId) + "\\root" ||
      manifest.artifactSinkRef != expectedEvidence) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }
  const JsonValue* rootComponents = Field(root, "labRootRelativeComponents");
  if (rootComponents == nullptr || rootComponents->kind != JsonKind::Array || rootComponents->array.size() != 3U) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }
  const std::array<std::string_view, 3> expectedComponents{"runs", expectedRunId, "root"};
  for (std::size_t index = 0U; index < expectedComponents.size(); ++index) {
    if (rootComponents->array[index].kind != JsonKind::String ||
        rootComponents->array[index].scalar != expectedComponents[index]) {
      result.error = MakeInputError(ErrorFamily::BoundaryRejected);
      return result;
    }
    manifest.labRootRelativeComponents.push_back(rootComponents->array[index].scalar);
  }
  if (!ParseExpectedIdentity(Field(root, "expectedRootIdentity"), manifest.expectedRootIdentity) ||
      !ParseExpectedIdentity(Field(root, "expectedEvidenceSinkIdentity"), manifest.expectedEvidenceSinkIdentity)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  const JsonValue* cases = Field(root, "cases");
  if (cases == nullptr || cases->kind != JsonKind::Array || cases->array.size() != kP2MaximumCases) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  for (const JsonValue& value : cases->array) {
    if (!HasOnlyFields(value, {"caseId", "evidenceIds", "phase", "directoryComponent",
        "expectedDirectoryIdentity", "expectedEntries", "requestedOperationProfileId",
        "expectedSupportDisposition"})) {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    P2ManifestCase item;
    std::string disposition;
    if (!GetString(value, "caseId", item.caseId) || !IsP2CaseId(item.caseId) ||
        !GetString(value, "phase", item.phase) || item.phase != "P2" ||
        !GetString(value, "directoryComponent", item.directoryComponent) ||
        !IsValidChildComponent(item.directoryComponent) || item.directoryComponent != P2DirectoryForCase(item.caseId) ||
        !ParseExpectedIdentity(Field(value, "expectedDirectoryIdentity"), item.expectedDirectoryIdentity) ||
        !GetString(value, "requestedOperationProfileId", item.requestedOperationProfileId) ||
        !GetString(value, "expectedSupportDisposition", disposition) || !ParseP1State(disposition, item.expectedSupportDisposition)) {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    const JsonValue* evidenceIds = Field(value, "evidenceIds");
    if (evidenceIds == nullptr || evidenceIds->kind != JsonKind::Array || evidenceIds->array.size() != 1U ||
        evidenceIds->array[0].kind != JsonKind::String || evidenceIds->array[0].scalar != "WIN-ENUM-01") {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    item.evidenceIds.push_back("WIN-ENUM-01");
    const JsonValue* expectedEntries = Field(value, "expectedEntries");
    if (expectedEntries == nullptr || expectedEntries->kind != JsonKind::Array ||
        expectedEntries->array.size() > kP2MaximumEntriesPerCase ||
        (item.caseId == "LAB-NORMAL-04" && !expectedEntries->array.empty()) ||
        (item.caseId != "LAB-NORMAL-04" && expectedEntries->array.empty())) {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    for (const JsonValue& entryValue : expectedEntries->array) {
      if (!HasOnlyFields(entryValue, {"component", "expectedObjectKind", "expectedIdentity"})) {
        result.error = MakeInputError(ErrorFamily::InputInvalid);
        return result;
      }
      P2ManifestEntry entry;
      if (!GetString(entryValue, "component", entry.component) || !IsValidChildComponent(entry.component) ||
          !GetString(entryValue, "expectedObjectKind", entry.expectedObjectKind) ||
          (entry.expectedObjectKind != "file" && entry.expectedObjectKind != "directory") ||
          !ParseExpectedIdentity(Field(entryValue, "expectedIdentity"), entry.expectedIdentity) ||
          std::any_of(item.expectedEntries.begin(), item.expectedEntries.end(),
                      [&](const P2ManifestEntry& previous) { return previous.component == entry.component; })) {
        result.error = MakeInputError(ErrorFamily::InputInvalid);
        return result;
      }
      item.expectedEntries.push_back(std::move(entry));
    }
    if (std::any_of(manifest.cases.begin(), manifest.cases.end(),
                    [&](const P2ManifestCase& previous) { return previous.caseId == item.caseId; })) {
      result.error = MakeInputError(ErrorFamily::InputInvalid);
      return result;
    }
    manifest.cases.push_back(std::move(item));
  }
  const JsonValue* ownership = Field(root, "ownership");
  const JsonValue* destructive = ownership == nullptr ? nullptr : Field(*ownership, "destructiveOperations");
  if (ownership == nullptr || !HasOnlyFields(*ownership, {"controller", "observer", "destructiveOperations"}) ||
      !GetString(*ownership, "controller", manifest.ownership.controller) ||
      !GetString(*ownership, "observer", manifest.ownership.observer) || destructive == nullptr ||
      destructive->kind != JsonKind::Boolean || destructive->booleanValue) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }
  manifest.ownership.destructiveOperations = false;
  const JsonValue* limits = Field(root, "limits");
  if (limits == nullptr || !HasOnlyFields(*limits, {"maxManifestBytes", "maxArtifactBytes", "maxRunBytes", "maxCases",
      "maxChildComponentBytes", "maxEntriesPerCase", "maxComponentBytes", "maxEnumerationBufferBytes",
      "maxEnumerationCallsPerCase", "maxParsedRecords"})) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  auto readLimit = [&](const char* name, std::uint64_t& output) {
    const JsonValue* value = Field(*limits, name);
    return value != nullptr && ParseUnsigned(*value, output);
  };
  if (!readLimit("maxManifestBytes", manifest.limits.maxManifestBytes) ||
      !readLimit("maxArtifactBytes", manifest.limits.maxArtifactBytes) ||
      !readLimit("maxRunBytes", manifest.limits.maxRunBytes) || !readLimit("maxCases", manifest.limits.maxCases) ||
      !readLimit("maxChildComponentBytes", manifest.limits.maxChildComponentBytes) ||
      !readLimit("maxEntriesPerCase", manifest.maxEntriesPerCase) || !readLimit("maxComponentBytes", manifest.maxComponentBytes) ||
      !readLimit("maxEnumerationBufferBytes", manifest.maxEnumerationBufferBytes) ||
      !readLimit("maxEnumerationCallsPerCase", manifest.maxEnumerationCallsPerCase) ||
      !readLimit("maxParsedRecords", manifest.maxParsedRecords) ||
      manifest.limits.maxManifestBytes != kManifestMaximumBytes || manifest.limits.maxArtifactBytes != kArtifactMaximumBytes ||
      manifest.limits.maxRunBytes != kRunMaximumBytes || manifest.limits.maxCases != kP2MaximumCases ||
      manifest.limits.maxChildComponentBytes != kMaximumChildComponentBytes ||
      manifest.maxEntriesPerCase != kP2MaximumEntriesPerCase || manifest.maxComponentBytes != kP2MaximumComponentBytes ||
      manifest.maxEnumerationBufferBytes != kP2MaximumEnumerationBufferBytes ||
      manifest.maxEnumerationCallsPerCase != kP2MaximumEnumerationCallsPerCase || manifest.maxParsedRecords != kP2MaximumParsedRecords) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    return result;
  }
  manifest.manifestPath = ExpectedP2ManifestPath(expectedRunId);
  manifest.labRootPath = ToWideAscii(manifest.labRoot);
  manifest.evidencePath = ToWideAscii(manifest.artifactSinkRef);
  manifest.validatedPayload.assign(payload);
  if (manifest.labRootPath.empty() || manifest.evidencePath.empty()) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }
  result.success = true;
  result.manifest = std::move(manifest);
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

P2ManifestReadResult ReadAndValidateP2Manifest(const std::string_view runId) noexcept {
  P2ManifestReadResult result;
  if (!IsValidRunId(runId)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  const std::wstring path = ExpectedP2ManifestPath(runId);
  const HANDLE raw = CreateFileW(path.c_str(), profile::kManifestReadDesiredAccess, profile::kManifestReadShareMode,
                                 nullptr, profile::kManifestReadCreationDisposition, profile::kManifestReadFlags, nullptr);
  if (raw == INVALID_HANDLE_VALUE) {
    result.error = MakeWin32Error(GetLastError());
    return result;
  }
  WinHandle handle(raw);
  const TagObservation tag = QueryTagInfo(handle.get());
  if (!tag.success || (tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0U ||
      (tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0U || tag.reparseTag != 0U) {
    result.error = tag.success ? MakeInputError(ErrorFamily::ObjectTypeRejected) : tag.error;
    CloseManifestHandle(handle, result.error);
    result.manifestClose = handle.close_result();
    return result;
  }
  LARGE_INTEGER size{};
  if (!GetFileSizeEx(handle.get(), &size) || size.QuadPart <= 0 ||
      static_cast<std::uint64_t>(size.QuadPart) > kManifestMaximumBytes ||
      size.QuadPart > static_cast<LONGLONG>(std::numeric_limits<DWORD>::max())) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    CloseManifestHandle(handle, result.error);
    result.manifestClose = handle.close_result();
    return result;
  }
  std::string payload(static_cast<std::size_t>(size.QuadPart), '\0');
  DWORD read = 0;
  if (!ReadFile(handle.get(), payload.data(), static_cast<DWORD>(payload.size()), &read, nullptr)) {
    result.error = MakeWin32Error(GetLastError());
    CloseManifestHandle(handle, result.error);
    result.manifestClose = handle.close_result();
    return result;
  }
  if (read != payload.size()) {
    result.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
    CloseManifestHandle(handle, result.error);
    result.manifestClose = handle.close_result();
    return result;
  }
  P2ManifestReadResult parsed = ParseAndValidateP2Manifest(payload, runId);
  CloseManifestHandle(handle, parsed.error);
  parsed.manifestClose = handle.close_result();
  if (!parsed.manifestClose.succeeded) parsed.success = false;
  return parsed;
}
}  // namespace palguard::p0
