import React from 'react';

const GradeSelect = ({ grades, selectedGrade, onSelect }) => {
  return (
    <div className="grade-select">
      <h3>Select Estimate</h3>
      <div className="grade-buttons">
        {grades.map((grade) => (
          <button
            key={grade}
            className={`grade-button ${selectedGrade === grade ? 'selected' : ''}`}
            onClick={() => onSelect(grade)}
          >
            {grade}
          </button>
        ))}
      </div>
      {selectedGrade && (
        <p className="selected-info">Selected: <strong>{selectedGrade}</strong></p>
      )}
    </div>
  );
};

export default GradeSelect;