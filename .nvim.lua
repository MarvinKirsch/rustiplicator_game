-- Project-specific Flutter configuration
-- This file is automatically loaded by flutter-tools.nvim

require('flutter-tools').setup_project({
  {
    name = 'Development',
    flavor = 'dev',
    target = 'lib/main_dev.dart',
    dart_define = {
      API_URL = 'https://dev.api.com',
    },
  },
  {
    name = 'Production',
    flavor = 'prod', 
    target = 'lib/main.dart',
    dart_define = {
      API_URL = 'https://api.com',
    },
  }
})