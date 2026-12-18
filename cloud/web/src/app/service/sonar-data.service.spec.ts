import { TestBed } from '@angular/core/testing';

import { SonarDataService } from './sonar-data.service';

describe('SonarDataService', () => {
  let service: SonarDataService;

  beforeEach(() => {
    TestBed.configureTestingModule({});
    service = TestBed.inject(SonarDataService);
  });

  it('should be created', () => {
    expect(service).toBeTruthy();
  });
});
