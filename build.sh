docker run --rm \
  -v ${PWD}:/local openapitools/openapi-generator-cli generate \
  -i /local/api.yaml \
  -g rust \
  -o /local/out/rust
